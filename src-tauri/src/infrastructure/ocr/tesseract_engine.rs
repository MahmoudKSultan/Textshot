use crate::application::interfaces::ocr_provider::OcrEngine;
use crate::application::use_cases::ocr_processing::normalize_text;
use crate::domain::models::{ExtractionMode, LanguageInfo, OcrOptions, OcrResult};
use crate::infrastructure::ocr::model_manager::{discover_installed_languages, user_tessdata_dir};
use crate::infrastructure::ocr::preprocess::preprocess_for_ocr;
use crate::shared::errors::AppError;
use crate::shared::utils::validate_language_spec;
use image::DynamicImage;
use parking_lot::Mutex;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::Instant;

struct WorkerRequest {
    png_bytes: Vec<u8>,
    tessdata_dir: Option<PathBuf>,
    lang: String,
    psm: i32,
    preserve_spaces: bool,
    reconstruct_layout: bool,
    reply: mpsc::Sender<Result<(String, f64), AppError>>,
}

/// Reconstruct pixel-accurate leading indentation and inter-word/column spacing from
/// Tesseract TSV word bounding boxes (`level == 5`), preserving exact original characters.
fn reconstruct_text_from_tsv(tsv: &str, preserve_columns: bool) -> Option<String> {
    #[derive(Debug)]
    struct WordBox {
        left: i32,
        width: i32,
        text: String,
    }

    let mut lines: BTreeMap<(i32, i32, i32, i32), Vec<WordBox>> = BTreeMap::new();
    let mut total_width: f64 = 0.0;
    let mut total_chars: usize = 0;

    for row in tsv.lines().skip(1) {
        let cols: Vec<&str> = row.split('\t').collect();
        if cols.len() < 12 {
            continue;
        }
        let level: i32 = cols[0].parse().unwrap_or(0);
        if level != 5 {
            continue;
        }
        let text = cols[11];
        if text.trim().is_empty() {
            continue;
        }
        let page: i32 = cols[1].parse().unwrap_or(0);
        let block: i32 = cols[2].parse().unwrap_or(0);
        let par: i32 = cols[3].parse().unwrap_or(0);
        let line: i32 = cols[4].parse().unwrap_or(0);
        let left: i32 = cols[6].parse().unwrap_or(0);
        let width: i32 = cols[8].parse().unwrap_or(0);

        let chars = text.chars().count();
        if chars > 0 && width > 0 {
            total_width += width as f64;
            total_chars += chars;
        }

        lines
            .entry((page, block, par, line))
            .or_default()
            .push(WordBox {
                left,
                width,
                text: text.to_string(),
            });
    }

    if lines.is_empty() || total_chars == 0 {
        return None;
    }

    let avg_char_w = (total_width / total_chars as f64).max(4.0);
    let min_left = lines
        .values()
        .filter_map(|words| words.iter().map(|w| w.left).min())
        .min()
        .unwrap_or(0);

    let mut out_lines = Vec::with_capacity(lines.len());
    for mut words in lines.into_values() {
        words.sort_by_key(|w| w.left);
        let first_left = words[0].left;
        let indent_raw = ((first_left - min_left).max(0) as f64 / avg_char_w).round() as usize;
        // Snap small 1-char jitter to 0, otherwise preserve exact indentation width
        let indent = if indent_raw <= 1 { 0 } else { indent_raw };

        let mut line_str = String::new();
        for _ in 0..indent {
            line_str.push(' ');
        }

        let mut prev_right = first_left;
        for (idx, w) in words.iter().enumerate() {
            if idx > 0 {
                let gap_px = (w.left - prev_right).max(0) as f64;
                let spaces = if preserve_columns {
                    (gap_px / avg_char_w).round().max(1.0) as usize
                } else {
                    1
                };
                for _ in 0..spaces {
                    line_str.push(' ');
                }
            }
            line_str.push_str(&w.text);
            prev_right = w.left + w.width;
        }
        out_lines.push(line_str);
    }

    Some(out_lines.join("\n"))
}

/// Dedicated warm Tesseract worker thread caching `leptess::LepTess` across captures
/// and cleanly joining on Drop so Tesseract's ObjectCache releases without leak warnings.
struct WarmTesseractWorker {
    tx: Mutex<Option<mpsc::Sender<WorkerRequest>>>,
    handle: Mutex<Option<JoinHandle<()>>>,
}

impl WarmTesseractWorker {
    fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<WorkerRequest>();
        let handle = std::thread::Builder::new()
            .name("textshot-tesseract-worker".to_string())
            .spawn(move || {
                let mut cached_key: Option<(Option<PathBuf>, String)> = None;
                let mut cached_api: Option<leptess::LepTess> = None;

                while let Ok(req) = rx.recv() {
                    let key = (req.tessdata_dir.clone(), req.lang.clone());
                    let res = (|| -> Result<(String, f64), AppError> {
                        if cached_key.as_ref() != Some(&key) || cached_api.is_none() {
                            let dir_str = req.tessdata_dir.as_ref().and_then(|p| p.to_str());
                            let api = leptess::LepTess::new(dir_str, &req.lang).map_err(|e| {
                                tracing::error!(
                                    "Failed to initialize Tesseract (lang={}): {:?}",
                                    req.lang,
                                    e
                                );
                                AppError::MissingLanguagePack(req.lang.clone())
                            })?;
                            cached_api = Some(api);
                            cached_key = Some(key);
                        }

                        let api = cached_api
                            .as_mut()
                            .ok_or_else(|| AppError::OcrFailed("Worker cache missing".into()))?;

                        let _ = api.set_variable(
                            leptess::Variable::TesseditPagesegMode,
                            &req.psm.to_string(),
                        );
                        let _ = api.set_variable(
                            leptess::Variable::PreserveInterwordSpaces,
                            if req.preserve_spaces { "1" } else { "0" },
                        );
                        let _ = api.set_variable(leptess::Variable::UserDefinedDpi, "300");

                        api.set_image_from_mem(&req.png_bytes).map_err(|e| {
                            tracing::error!(
                                "Failed to load preprocessed PNG into Tesseract: {:?}",
                                e
                            );
                            AppError::OcrFailed("Failed to decode preprocessed image".to_string())
                        })?;
                        api.set_source_resolution(300);

                        let text = if req.reconstruct_layout {
                            let tsv = api.get_tsv_text(0).map_err(|e| {
                                tracing::error!("Tesseract TSV extraction failed: {:?}", e);
                                AppError::OcrFailed("Tesseract TSV recognition error".to_string())
                            })?;
                            match reconstruct_text_from_tsv(&tsv, req.preserve_spaces) {
                                Some(reconstructed) => reconstructed,
                                None => api.get_utf8_text().map_err(|e| {
                                    AppError::OcrFailed(format!("Tesseract error: {:?}", e))
                                })?,
                            }
                        } else {
                            api.get_utf8_text().map_err(|e| {
                                tracing::error!("Tesseract text extraction failed: {:?}", e);
                                AppError::OcrFailed("Tesseract recognition error".to_string())
                            })?
                        };

                        let conf = (api.mean_text_conf() as f64).clamp(0.0, 100.0);
                        Ok((text, conf))
                    })();

                    if res.is_err() {
                        cached_api = None;
                        cached_key = None;
                    }
                    let _ = req.reply.send(res);
                }
                // Explicit drop inside worker thread before exit
                drop(cached_api);
            })
            .ok();

        Self {
            tx: Mutex::new(Some(tx)),
            handle: Mutex::new(handle),
        }
    }

    fn execute(
        &self,
        png_bytes: Vec<u8>,
        tessdata_dir: Option<PathBuf>,
        lang: String,
        psm: i32,
        preserve_spaces: bool,
        reconstruct_layout: bool,
    ) -> Result<(String, f64), AppError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        let req = WorkerRequest {
            png_bytes,
            tessdata_dir,
            lang,
            psm,
            preserve_spaces,
            reconstruct_layout,
            reply: reply_tx,
        };
        let guard = self.tx.lock();
        let sender = guard
            .as_ref()
            .ok_or_else(|| AppError::OcrFailed("OCR worker shut down".to_string()))?;
        sender
            .send(req)
            .map_err(|_| AppError::OcrFailed("OCR worker thread stopped".to_string()))?;
        drop(guard);

        reply_rx
            .recv()
            .map_err(|_| AppError::OcrFailed("OCR worker did not return a result".to_string()))?
    }
}

impl Drop for WarmTesseractWorker {
    fn drop(&mut self) {
        // Closing channel causes worker loop to exit and drop `LepTess` cleanly
        let _ = self.tx.lock().take();
        if let Some(h) = self.handle.lock().take() {
            let _ = h.join();
        }
    }
}

pub struct TesseractEngine {
    worker: WarmTesseractWorker,
    custom_tessdata_dir: Option<PathBuf>,
}

impl TesseractEngine {
    pub fn new(custom_tessdata_dir: Option<PathBuf>) -> Self {
        Self {
            worker: WarmTesseractWorker::spawn(),
            custom_tessdata_dir,
        }
    }

    fn resolve_tessdata_dir(&self, langs: &[&str]) -> Option<PathBuf> {
        let user_dir = self
            .custom_tessdata_dir
            .clone()
            .unwrap_or_else(user_tessdata_dir);
        if user_dir.is_dir()
            && langs
                .iter()
                .all(|l| user_dir.join(format!("{}.traineddata", l)).is_file())
        {
            return Some(user_dir);
        }
        None
    }

    fn resolve_language_spec(&self, requested: &str) -> Result<String, AppError> {
        let clean = validate_language_spec(requested)?;
        let installed = self.available_languages();
        let installed_codes: Vec<&str> = installed
            .iter()
            .filter(|l| l.installed)
            .map(|l| l.code.as_str())
            .collect();

        if installed_codes.is_empty() {
            return Err(AppError::MissingLanguagePack("eng".to_string()));
        }

        if clean == "auto" {
            let has_eng = installed_codes.contains(&"eng");
            let has_ara = installed_codes.contains(&"ara");
            return Ok(match (has_eng, has_ara) {
                (true, true) => "eng+ara".to_string(),
                (true, false) => "eng".to_string(),
                (false, true) => "ara".to_string(),
                (false, false) => installed_codes[0].to_string(),
            });
        }

        let requested_parts: Vec<&str> = clean.split('+').filter(|p| !p.is_empty()).collect();
        let missing: Vec<&str> = requested_parts
            .iter()
            .copied()
            .filter(|p| !installed_codes.contains(p))
            .collect();

        if !missing.is_empty() {
            return Err(AppError::MissingLanguagePack(missing.join("+")));
        }

        Ok(clean)
    }

    fn choose_psm(mode: ExtractionMode, orig_w: u32, orig_h: u32) -> (i32, bool, bool) {
        match mode {
            ExtractionMode::Code => (6, false, true),
            ExtractionMode::Table => (6, true, true),
            ExtractionMode::SingleLine => {
                if orig_h <= 56 {
                    (7, false, false)
                } else {
                    (6, false, false)
                }
            }
            ExtractionMode::Prose => (3, false, false),
            ExtractionMode::Auto => {
                if orig_w <= 1400 && orig_h <= 1000 {
                    (6, false, false)
                } else {
                    (3, false, false)
                }
            }
        }
    }
}

impl Default for TesseractEngine {
    fn default() -> Self {
        Self::new(None)
    }
}

fn script_ratios(text: &str) -> (f64, f64) {
    let mut arabic = 0usize;
    let mut latin = 0usize;
    for ch in text.chars() {
        if ('\u{0600}'..='\u{06FF}').contains(&ch) || ('\u{0750}'..='\u{077F}').contains(&ch) {
            arabic += 1;
        } else if ch.is_ascii_alphabetic() {
            latin += 1;
        }
    }
    let total = (arabic + latin).max(1) as f64;
    (arabic as f64 / total, latin as f64 / total)
}

impl OcrEngine for TesseractEngine {
    fn id(&self) -> &'static str {
        "tesseract"
    }

    fn recognize(&self, image: &DynamicImage, options: &OcrOptions) -> Result<OcrResult, AppError> {
        let mut lang = self.resolve_language_spec(&options.language)?;
        let is_auto = options.language.trim() == "auto";
        let includes_arabic = lang.split('+').any(|p| p == "ara");

        let t_pre = Instant::now();
        let pre = preprocess_for_ocr(image, options.mode, includes_arabic)?;
        let preprocess_ms = t_pre.elapsed().as_millis() as u64;

        let (psm, preserve_spaces, reconstruct_layout) =
            Self::choose_psm(options.mode, pre.orig_width, pre.orig_height);
        let lang_parts: Vec<&str> = lang.split('+').collect();
        let tessdata_dir = self.resolve_tessdata_dir(&lang_parts);

        let t_rec = Instant::now();
        let (mut raw_text, mut confidence) = self.worker.execute(
            pre.png_bytes.clone(),
            tessdata_dir,
            lang.clone(),
            psm,
            preserve_spaces,
            reconstruct_layout,
        )?;

        // Smart automatic script refinement (zero ground-truth labels!)
        if is_auto && lang == "eng+ara" && !raw_text.trim().is_empty() {
            let (ar_ratio, en_ratio) = script_ratios(&raw_text);
            if ar_ratio > 0.85 && confidence < 90.0 {
                let ara_dir = self.resolve_tessdata_dir(&["ara"]);
                if let Ok((refined_text, refined_conf)) = self.worker.execute(
                    pre.png_bytes.clone(),
                    ara_dir,
                    "ara".to_string(),
                    psm,
                    preserve_spaces,
                    false,
                ) {
                    if refined_conf >= confidence && !refined_text.trim().is_empty() {
                        raw_text = refined_text;
                        confidence = refined_conf;
                        lang = "ara".to_string();
                    }
                }
            } else if en_ratio > 0.92
                && (confidence < 90.0
                    || matches!(options.mode, ExtractionMode::Code | ExtractionMode::Table))
            {
                let eng_dir = self.resolve_tessdata_dir(&["eng"]);
                if let Ok((refined_text, refined_conf)) = self.worker.execute(
                    pre.png_bytes,
                    eng_dir,
                    "eng".to_string(),
                    psm,
                    preserve_spaces,
                    reconstruct_layout,
                ) {
                    if refined_conf >= confidence - 2.0 && !refined_text.trim().is_empty() {
                        raw_text = refined_text;
                        confidence = refined_conf;
                        lang = "eng".to_string();
                    }
                }
            }
        }

        let recognize_ms = t_rec.elapsed().as_millis() as u64;
        let text = normalize_text(&raw_text, options.mode, options.strip_bidi_controls);

        tracing::info!(
            engine = "tesseract",
            lang = %lang,
            psm,
            dark_mode = pre.was_dark_mode,
            scale = pre.scale_factor,
            preprocess_ms,
            recognize_ms,
            chars = text.len(),
            confidence = format!("{:.1}", confidence),
            "OCR completed"
        );

        Ok(OcrResult {
            text,
            raw_text,
            confidence,
            language_used: lang,
            engine_id: self.id().to_string(),
            preprocess_ms,
            recognize_ms,
        })
    }

    fn available_languages(&self) -> Vec<LanguageInfo> {
        discover_installed_languages(self.custom_tessdata_dir.as_deref())
    }

    fn is_available(&self) -> bool {
        self.available_languages().iter().any(|l| l.installed)
    }
}
