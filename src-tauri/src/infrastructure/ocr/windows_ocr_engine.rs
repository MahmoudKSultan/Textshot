#![cfg(target_os = "windows")]

use crate::application::interfaces::ocr_provider::OcrEngine;
use crate::application::use_cases::ocr_processing::normalize_text;
use crate::domain::models::{LanguageInfo, OcrOptions, OcrResult};
use crate::shared::errors::AppError;
use image::DynamicImage;
use std::time::Instant;
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine as WinOcrEngine;
use windows::Security::Cryptography::CryptographicBuffer;

pub struct WindowsOcrEngine;

impl WindowsOcrEngine {
    pub fn new() -> Self {
        Self
    }

    fn map_lang_to_bcp47(lang: &str) -> &str {
        match lang.split('+').next().unwrap_or("eng") {
            "ara" => "ar",
            "fra" => "fr",
            "spa" => "es",
            "deu" => "de",
            _ => "en-US",
        }
    }
}

impl Default for WindowsOcrEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl OcrEngine for WindowsOcrEngine {
    fn id(&self) -> &'static str {
        "windows_ocr"
    }

    fn recognize(&self, image: &DynamicImage, options: &OcrOptions) -> Result<OcrResult, AppError> {
        let t_pre = Instant::now();
        let rgba = image.to_rgba8();
        let (w, h) = rgba.dimensions();
        // Convert RGBA -> BGRA8 for Windows SoftwareBitmap
        let mut bgra = rgba.into_raw();
        for chunk in bgra.chunks_exact_mut(4) {
            chunk.swap(0, 2);
        }
        let preprocess_ms = t_pre.elapsed().as_millis() as u64;

        let t_rec = Instant::now();
        let buffer = CryptographicBuffer::CreateFromByteArray(&bgra)
            .map_err(|e| AppError::OcrFailed(format!("WinRT buffer creation failed: {}", e)))?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
            &buffer,
            BitmapPixelFormat::Bgra8,
            w as i32,
            h as i32,
        )
        .map_err(|e| AppError::OcrFailed(format!("SoftwareBitmap creation failed: {}", e)))?;

        let engine = if options.language == "auto" {
            WinOcrEngine::TryCreateFromUserProfileLanguages()
                .map_err(|e| AppError::OcrFailed(format!("Windows OCR init failed: {}", e)))?
        } else {
            let tag = Self::map_lang_to_bcp47(&options.language);
            let lang = Language::CreateLanguage(&tag.into())
                .map_err(|e| AppError::MissingLanguagePack(format!("{} ({})", tag, e)))?;
            WinOcrEngine::TryCreateFromLanguage(&lang).map_err(|_| {
                AppError::MissingLanguagePack(format!(
                    "Windows OCR language pack '{}' is not installed",
                    tag
                ))
            })?
        };

        let op = engine
            .RecognizeAsync(&bitmap)
            .map_err(|e| AppError::OcrFailed(format!("Windows RecognizeAsync failed: {}", e)))?;
        let win_result = op
            .get()
            .map_err(|e| AppError::OcrFailed(format!("Windows OCR execution failed: {}", e)))?;

        let lines = win_result
            .Lines()
            .map_err(|e| AppError::OcrFailed(format!("Failed reading OCR lines: {}", e)))?;

        let mut collected = Vec::new();
        for line in lines {
            if let Ok(t) = line.Text() {
                collected.push(t.to_string());
            }
        }
        let raw_text = collected.join("\n");
        let recognize_ms = t_rec.elapsed().as_millis() as u64;
        let text = normalize_text(&raw_text, options.mode, options.strip_bidi_controls);

        Ok(OcrResult {
            text,
            raw_text,
            confidence: if collected.is_empty() { 0.0 } else { 95.0 },
            language_used: options.language.clone(),
            engine_id: self.id().to_string(),
            preprocess_ms,
            recognize_ms,
        })
    }

    fn available_languages(&self) -> Vec<LanguageInfo> {
        let mut out = Vec::new();
        if let Ok(langs) = WinOcrEngine::AvailableRecognizerLanguages() {
            for l in langs {
                if let Ok(tag) = l.LanguageTag() {
                    let s = tag.to_string();
                    let name = l
                        .DisplayName()
                        .map(|d| d.to_string())
                        .unwrap_or_else(|_| s.clone());
                    let rtl = s.starts_with("ar") || s.starts_with("he");
                    out.push(LanguageInfo {
                        code: s.clone(),
                        name: name.clone(),
                        native_name: name,
                        installed: true,
                        is_best_model: true,
                        rtl,
                    });
                }
            }
        }
        out
    }

    fn is_available(&self) -> bool {
        WinOcrEngine::TryCreateFromUserProfileLanguages().is_ok()
    }
}
