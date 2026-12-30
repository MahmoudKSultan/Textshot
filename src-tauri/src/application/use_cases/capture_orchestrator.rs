use crate::application::interfaces::capture_provider::ScreenCaptureProvider;
use crate::application::interfaces::clipboard_provider::ClipboardProvider;
use crate::application::interfaces::notification_provider::NotificationProvider;
use crate::application::use_cases::ocr_processing::merge_additive_text;
use crate::domain::models::{
    CaptureOutcome, CaptureSource, ExtractionMode, OcrHistoryItem, OcrOptions,
};
use crate::infrastructure::ocr::preprocess::decode_image_checked;
use crate::infrastructure::ocr::registry::OcrEngineRegistry;
use crate::shared::config::{prune_history, AppSettings, ConfigStore};
use crate::shared::errors::AppError;
use crate::shared::utils::{
    atomic_write_private, format_filename_timestamp, format_local_iso, format_local_time,
};
use image::DynamicImage;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

/// RAII guard guaranteeing `capture_in_progress` is ALWAYS reset on return, error, or panic (TS-014).
struct InFlightGuard<'a>(&'a AtomicBool);

impl Drop for InFlightGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// Optional per-capture overrides (e.g., Code capture shortcut or one-off UI selection).
#[derive(Debug, Clone, Default)]
pub struct CaptureRequest {
    pub language_override: Option<String>,
    pub mode_override: Option<ExtractionMode>,
    pub auto_copy_override: Option<bool>,
    pub additive_override: Option<bool>,
    pub triggered_from_background: bool,
}

/// Authoritative capture & OCR orchestrator shared by ALL entry points:
/// UI button, System Tray, Global Shortcuts, CLI `--capture`, Clipboard Image, and Image Files.
pub struct CaptureOrchestrator {
    capture: Arc<dyn ScreenCaptureProvider>,
    ocr: Arc<OcrEngineRegistry>,
    clipboard: Arc<dyn ClipboardProvider>,
    notifications: Arc<dyn NotificationProvider>,
    in_flight: AtomicBool,
}

impl CaptureOrchestrator {
    pub fn new(
        capture: Arc<dyn ScreenCaptureProvider>,
        ocr: Arc<OcrEngineRegistry>,
        clipboard: Arc<dyn ClipboardProvider>,
        notifications: Arc<dyn NotificationProvider>,
    ) -> Self {
        Self {
            capture,
            ocr,
            clipboard,
            notifications,
            in_flight: AtomicBool::new(false),
        }
    }

    pub fn is_capturing(&self) -> bool {
        self.in_flight.load(Ordering::SeqCst)
    }

    fn acquire_guard(&self) -> Result<InFlightGuard<'_>, AppError> {
        self.in_flight
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map_err(|_| AppError::CaptureInProgress)?;
        Ok(InFlightGuard(&self.in_flight))
    }

    /// Execute interactive screen-region capture -> OCR -> clipboard -> notification.
    pub async fn run_interactive(
        &self,
        settings: &AppSettings,
        req: CaptureRequest,
    ) -> Result<CaptureOutcome, AppError> {
        let _guard = self.acquire_guard()?;
        let t0 = Instant::now();

        let raw_bytes = self.capture.capture_interactive().await?;
        let saved_path = if settings.save_screenshot {
            self.save_screenshot_to_pictures(&raw_bytes).ok()
        } else {
            None
        };

        let image = tokio::task::spawn_blocking(move || decode_image_checked(&raw_bytes))
            .await
            .map_err(|e| AppError::Internal(format!("Image decode task failed: {}", e)))??;

        self.process_image(
            image,
            CaptureSource::Interactive,
            saved_path,
            settings,
            req,
            t0,
        )
        .await
    }

    /// Execute OCR directly on an image currently in the system clipboard.
    pub async fn run_clipboard_image(
        &self,
        settings: &AppSettings,
        req: CaptureRequest,
    ) -> Result<CaptureOutcome, AppError> {
        let _guard = self.acquire_guard()?;
        let t0 = Instant::now();

        let clipboard = Arc::clone(&self.clipboard);
        let image = tokio::task::spawn_blocking(move || clipboard.read_image())
            .await
            .map_err(|e| AppError::Internal(format!("Clipboard read task failed: {}", e)))??
            .ok_or(AppError::ClipboardNoImage)?;

        self.process_image(
            image,
            CaptureSource::ClipboardImage,
            None,
            settings,
            req,
            t0,
        )
        .await
    }

    /// Execute OCR on image bytes provided from drag-and-drop or file picker.
    pub async fn run_image_bytes(
        &self,
        raw_bytes: Vec<u8>,
        settings: &AppSettings,
        req: CaptureRequest,
    ) -> Result<CaptureOutcome, AppError> {
        let _guard = self.acquire_guard()?;
        let t0 = Instant::now();

        let image = tokio::task::spawn_blocking(move || decode_image_checked(&raw_bytes))
            .await
            .map_err(|e| AppError::Internal(format!("Image decode task failed: {}", e)))??;

        self.process_image(image, CaptureSource::ImageFile, None, settings, req, t0)
            .await
    }

    async fn process_image(
        &self,
        image: DynamicImage,
        source: CaptureSource,
        saved_screenshot_path: Option<String>,
        settings: &AppSettings,
        req: CaptureRequest,
        started_at: Instant,
    ) -> Result<CaptureOutcome, AppError> {
        let mode = req.mode_override.unwrap_or(settings.extraction_mode);
        let language = req
            .language_override
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| settings.ocr_language.clone());
        let auto_copy = req.auto_copy_override.unwrap_or(settings.auto_copy);
        let additive = req.additive_override.unwrap_or(settings.additive_mode);

        let ocr_opts = OcrOptions {
            language,
            mode,
            strip_bidi_controls: settings.strip_bidi_controls,
            engine_preference: settings.ocr_engine.clone(),
        };

        let ocr = Arc::clone(&self.ocr);
        let ocr_result = tokio::task::spawn_blocking(move || ocr.recognize(&image, &ocr_opts))
            .await
            .map_err(|e| AppError::Internal(format!("OCR task panicked: {}", e)))??;

        if ocr_result.text.trim().is_empty() {
            return Err(AppError::NoTextDetected);
        }

        let mut copied = false;
        let mut appended = false;

        if auto_copy {
            let text_to_write = if additive {
                let prev = self.clipboard.read_text().unwrap_or_default();
                appended = !prev.trim().is_empty();
                merge_additive_text(&prev, &ocr_result.text)
            } else {
                ocr_result.text.clone()
            };

            self.clipboard.write_text(&text_to_write)?;
            copied = true;
        }

        let char_count = ocr_result.text.chars().count();
        let word_count = ocr_result.text.split_whitespace().count();
        let total_ms = started_at.elapsed().as_millis() as u64;

        let outcome = CaptureOutcome {
            text: ocr_result.text,
            confidence: ocr_result.confidence,
            language_used: ocr_result.language_used,
            engine_id: ocr_result.engine_id,
            mode,
            source,
            copied_to_clipboard: copied,
            appended_to_clipboard: appended,
            saved_screenshot_path,
            timestamp: format_local_time(),
            char_count,
            word_count,
            total_ms,
        };

        if settings.notify_on_capture && (req.triggered_from_background || copied) {
            let title = if appended {
                "TextShot — Appended to Clipboard"
            } else if copied {
                "TextShot — Copied to Clipboard"
            } else {
                "TextShot — Text Extracted"
            };
            // Privacy-safe default: never include raw extracted text unless explicitly opted in
            let body = if settings.notify_include_preview {
                let snippet: String = outcome.text.chars().take(80).collect();
                format!(
                    "{} ({} chars · {:.0}% accuracy) — Click to open",
                    snippet.replace('\n', " "),
                    char_count,
                    outcome.confidence
                )
            } else {
                format!(
                    "{} chars ({} words) · {:.0}% accuracy — Click to open",
                    char_count, word_count, outcome.confidence
                )
            };
            if let Err(e) = self.notifications.notify(title, &body) {
                tracing::warn!("Desktop notification failed: {}", e);
            }
        }

        Ok(outcome)
    }

    fn save_screenshot_to_pictures(&self, bytes: &[u8]) -> Result<String, AppError> {
        let base: PathBuf = dirs::picture_dir()
            .or_else(dirs::home_dir)
            .ok_or_else(|| AppError::StorageError("Could not resolve Pictures directory".into()))?;
        let dir = base.join("TextShot");
        let path = dir.join(format!("textshot_{}.png", format_filename_timestamp()));
        atomic_write_private(&path, bytes)?;
        tracing::info!("Saved screenshot to Pictures/TextShot");
        Ok(path.to_string_lossy().to_string())
    }
}

/// Record a capture into opt-in local history (no-op when `history_enabled == false`).
pub fn record_history_if_enabled(
    store: &ConfigStore,
    settings: &AppSettings,
    history: &mut Vec<OcrHistoryItem>,
    outcome: &CaptureOutcome,
) {
    if !settings.history_enabled {
        return;
    }
    let item = OcrHistoryItem {
        id: format!("{}_{}", format_filename_timestamp(), outcome.char_count),
        text: outcome.text.clone(),
        confidence: outcome.confidence,
        language_used: outcome.language_used.clone(),
        mode: outcome.mode,
        source: outcome.source,
        timestamp_iso: format_local_iso(),
        display_time: outcome.timestamp.clone(),
    };
    history.insert(0, item);
    prune_history(
        history,
        settings.history_retention_days,
        settings.history_max_items,
    );
    if let Err(e) = store.save_history(history) {
        tracing::warn!("Failed to persist history: {}", e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::interfaces::ocr_provider::OcrEngine;
    use crate::domain::models::{LanguageInfo, OcrResult};
    use parking_lot::Mutex;
    use std::sync::atomic::AtomicUsize;

    struct MockCapture {
        png: Vec<u8>,
        cancel: bool,
        delay_ms: u64,
        calls: AtomicUsize,
    }

    #[async_trait::async_trait]
    impl ScreenCaptureProvider for MockCapture {
        async fn capture_interactive(&self) -> Result<Vec<u8>, AppError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if self.delay_ms > 0 {
                tokio::time::sleep(std::time::Duration::from_millis(self.delay_ms)).await;
            }
            if self.cancel {
                Err(AppError::CaptureCancelled)
            } else {
                Ok(self.png.clone())
            }
        }
    }

    struct MockOcr {
        text: String,
    }

    impl OcrEngine for MockOcr {
        fn id(&self) -> &'static str {
            "mock"
        }
        fn recognize(
            &self,
            _img: &DynamicImage,
            _opts: &OcrOptions,
        ) -> Result<OcrResult, AppError> {
            Ok(OcrResult {
                text: self.text.clone(),
                raw_text: self.text.clone(),
                confidence: 96.0,
                language_used: "eng".into(),
                engine_id: "mock".into(),
                preprocess_ms: 1,
                recognize_ms: 2,
            })
        }
        fn available_languages(&self) -> Vec<LanguageInfo> {
            vec![]
        }
        fn is_available(&self) -> bool {
            true
        }
    }

    struct MockClipboard {
        text: Mutex<String>,
        writes: AtomicUsize,
    }

    impl ClipboardProvider for MockClipboard {
        fn write_text(&self, text: &str) -> Result<(), AppError> {
            *self.text.lock() = text.to_string();
            self.writes.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
        fn read_text(&self) -> Result<String, AppError> {
            Ok(self.text.lock().clone())
        }
        fn read_image(&self) -> Result<Option<DynamicImage>, AppError> {
            Ok(Some(DynamicImage::new_rgb8(32, 32)))
        }
    }

    struct MockNotify {
        sent: Mutex<Vec<(String, String)>>,
    }

    impl NotificationProvider for MockNotify {
        fn notify(&self, title: &str, body: &str) -> Result<(), AppError> {
            self.sent.lock().push((title.into(), body.into()));
            Ok(())
        }
    }

    fn tiny_png() -> Vec<u8> {
        let img = image::GrayImage::from_pixel(16, 16, image::Luma([255]));
        let mut out = std::io::Cursor::new(Vec::new());
        DynamicImage::ImageLuma8(img)
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        out.into_inner()
    }

    #[tokio::test]
    async fn cancel_returns_capture_cancelled_without_touching_clipboard() {
        let clip = Arc::new(MockClipboard {
            text: Mutex::new("keep-me".into()),
            writes: AtomicUsize::new(0),
        });
        let notify = Arc::new(MockNotify {
            sent: Mutex::new(vec![]),
        });
        let orch = CaptureOrchestrator::new(
            Arc::new(MockCapture {
                png: vec![],
                cancel: true,
                delay_ms: 0,
                calls: AtomicUsize::new(0),
            }),
            Arc::new(OcrEngineRegistry::from_engines(vec![Arc::new(MockOcr {
                text: "hi".into(),
            })])),
            clip.clone(),
            notify.clone(),
        );

        let res = orch
            .run_interactive(&AppSettings::default(), CaptureRequest::default())
            .await;
        assert!(matches!(res, Err(AppError::CaptureCancelled)));
        assert_eq!(clip.writes.load(Ordering::SeqCst), 0);
        assert_eq!(clip.read_text().unwrap(), "keep-me");
        assert!(notify.sent.lock().is_empty());
        assert!(!orch.is_capturing());
    }

    #[tokio::test]
    async fn empty_ocr_returns_no_text_detected_without_overwriting_clipboard() {
        let clip = Arc::new(MockClipboard {
            text: Mutex::new("existing".into()),
            writes: AtomicUsize::new(0),
        });
        let orch = CaptureOrchestrator::new(
            Arc::new(MockCapture {
                png: tiny_png(),
                cancel: false,
                delay_ms: 0,
                calls: AtomicUsize::new(0),
            }),
            Arc::new(OcrEngineRegistry::from_engines(vec![Arc::new(MockOcr {
                text: "   ".into(),
            })])),
            clip.clone(),
            Arc::new(MockNotify {
                sent: Mutex::new(vec![]),
            }),
        );

        let res = orch
            .run_interactive(&AppSettings::default(), CaptureRequest::default())
            .await;
        assert!(matches!(res, Err(AppError::NoTextDetected)));
        assert_eq!(clip.read_text().unwrap(), "existing");
    }

    #[tokio::test]
    async fn concurrent_captures_are_rejected_and_guard_resets() {
        let capture = Arc::new(MockCapture {
            png: tiny_png(),
            cancel: false,
            delay_ms: 80,
            calls: AtomicUsize::new(0),
        });
        let orch = Arc::new(CaptureOrchestrator::new(
            capture.clone(),
            Arc::new(OcrEngineRegistry::from_engines(vec![Arc::new(MockOcr {
                text: "Hello".into(),
            })])),
            Arc::new(MockClipboard {
                text: Mutex::new(String::new()),
                writes: AtomicUsize::new(0),
            }),
            Arc::new(MockNotify {
                sent: Mutex::new(vec![]),
            }),
        ));
        let settings = AppSettings::default();
        let o1 = orch.clone();
        let o2 = orch.clone();
        let s1 = settings.clone();
        let s2 = settings.clone();

        let (r1, r2) = tokio::join!(
            o1.run_interactive(&s1, CaptureRequest::default()),
            async move {
                tokio::time::sleep(std::time::Duration::from_millis(15)).await;
                o2.run_interactive(&s2, CaptureRequest::default()).await
            }
        );

        assert!(r1.is_ok());
        assert!(matches!(r2, Err(AppError::CaptureInProgress)));
        assert_eq!(capture.calls.load(Ordering::SeqCst), 1);
        assert!(!orch.is_capturing());
    }

    #[tokio::test]
    async fn privacy_safe_notification_never_leaks_text_by_default() {
        let notify = Arc::new(MockNotify {
            sent: Mutex::new(vec![]),
        });
        let orch = CaptureOrchestrator::new(
            Arc::new(MockCapture {
                png: tiny_png(),
                cancel: false,
                delay_ms: 0,
                calls: AtomicUsize::new(0),
            }),
            Arc::new(OcrEngineRegistry::from_engines(vec![Arc::new(MockOcr {
                text: "SUPER_SECRET_PASSWORD_123".into(),
            })])),
            Arc::new(MockClipboard {
                text: Mutex::new(String::new()),
                writes: AtomicUsize::new(0),
            }),
            notify.clone(),
        );
        let settings = AppSettings::default(); // notify_include_preview = false
        let out = orch
            .run_interactive(
                &settings,
                CaptureRequest {
                    triggered_from_background: true,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(out.text, "SUPER_SECRET_PASSWORD_123");
        let sent = notify.sent.lock();
        assert_eq!(sent.len(), 1);
        assert!(!sent[0].1.contains("SUPER_SECRET_PASSWORD_123"));
    }

    #[tokio::test]
    async fn additive_mode_appends_to_previous_clipboard() {
        let clip = Arc::new(MockClipboard {
            text: Mutex::new("First line".into()),
            writes: AtomicUsize::new(0),
        });
        let orch = CaptureOrchestrator::new(
            Arc::new(MockCapture {
                png: tiny_png(),
                cancel: false,
                delay_ms: 0,
                calls: AtomicUsize::new(0),
            }),
            Arc::new(OcrEngineRegistry::from_engines(vec![Arc::new(MockOcr {
                text: "Second line".into(),
            })])),
            clip.clone(),
            Arc::new(MockNotify {
                sent: Mutex::new(vec![]),
            }),
        );
        let settings = AppSettings {
            additive_mode: true,
            ..Default::default()
        };
        let out = orch
            .run_interactive(&settings, CaptureRequest::default())
            .await
            .unwrap();
        assert!(out.appended_to_clipboard);
        assert_eq!(clip.read_text().unwrap(), "First line\nSecond line");
    }
}
