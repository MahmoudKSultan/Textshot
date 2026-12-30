use crate::domain::models::{LanguageInfo, OcrOptions, OcrResult};
use crate::shared::errors::AppError;
use image::DynamicImage;

/// Pluggable OCR engine contract shared across Tesseract, Windows OCR, Apple Vision, and future ONNX backends.
pub trait OcrEngine: Send + Sync {
    fn id(&self) -> &'static str;
    fn recognize(&self, image: &DynamicImage, options: &OcrOptions) -> Result<OcrResult, AppError>;
    fn available_languages(&self) -> Vec<LanguageInfo>;
    fn is_available(&self) -> bool;
}
