use crate::application::interfaces::ocr_provider::OcrEngine;
use crate::domain::models::{LanguageInfo, OcrOptions, OcrResult};
use crate::shared::errors::AppError;
use image::DynamicImage;
use std::sync::Arc;

/// Pluggable OCR Engine Registry — selects the optimal available engine per OS or explicit user preference.
pub struct OcrEngineRegistry {
    engines: Vec<Arc<dyn OcrEngine>>,
}

impl OcrEngineRegistry {
    pub fn with_defaults() -> Self {
        let mut engines: Vec<Arc<dyn OcrEngine>> = Vec::new();

        #[cfg(target_os = "macos")]
        {
            engines.push(Arc::new(
                crate::infrastructure::ocr::apple_vision_engine::AppleVisionEngine::new(),
            ));
        }

        #[cfg(target_os = "windows")]
        {
            engines.push(Arc::new(
                crate::infrastructure::ocr::windows_ocr_engine::WindowsOcrEngine::new(),
            ));
        }

        #[cfg(any(target_os = "linux", feature = "ocr-tesseract"))]
        {
            engines.push(Arc::new(
                crate::infrastructure::ocr::tesseract_engine::TesseractEngine::default(),
            ));
        }

        Self { engines }
    }

    pub fn from_engines(engines: Vec<Arc<dyn OcrEngine>>) -> Self {
        Self { engines }
    }

    pub fn available_engine_ids(&self) -> Vec<String> {
        self.engines
            .iter()
            .filter(|e| e.is_available())
            .map(|e| e.id().to_string())
            .collect()
    }

    pub fn default_engine_id(&self) -> String {
        self.engines
            .iter()
            .find(|e| e.is_available())
            .map(|e| e.id().to_string())
            .unwrap_or_else(|| "none".to_string())
    }

    pub fn select(&self, preference: &str) -> Result<Arc<dyn OcrEngine>, AppError> {
        if preference != "auto" {
            if let Some(found) = self
                .engines
                .iter()
                .find(|e| e.id() == preference && e.is_available())
            {
                return Ok(Arc::clone(found));
            }
        }
        self.engines
            .iter()
            .find(|e| e.is_available())
            .map(Arc::clone)
            .ok_or_else(|| AppError::OcrFailed("No available OCR engine found".to_string()))
    }

    pub fn recognize(
        &self,
        image: &DynamicImage,
        options: &OcrOptions,
    ) -> Result<OcrResult, AppError> {
        let primary = self.select(&options.engine_preference)?;
        match primary.recognize(image, options) {
            Ok(res) => Ok(res),
            Err(AppError::MissingLanguagePack(missing)) => {
                // If native OS engine lacks a language pack, try fallback engine (e.g. Tesseract)
                if let Some(fallback) = self
                    .engines
                    .iter()
                    .find(|e| e.id() != primary.id() && e.is_available())
                {
                    tracing::info!(
                        "Primary engine {} missing '{}'; trying fallback {}",
                        primary.id(),
                        missing,
                        fallback.id()
                    );
                    fallback.recognize(image, options)
                } else {
                    Err(AppError::MissingLanguagePack(missing))
                }
            }
            Err(e) => Err(e),
        }
    }

    pub fn available_languages(&self, engine_pref: &str) -> Vec<LanguageInfo> {
        if let Ok(engine) = self.select(engine_pref) {
            return engine.available_languages();
        }
        Vec::new()
    }
}
