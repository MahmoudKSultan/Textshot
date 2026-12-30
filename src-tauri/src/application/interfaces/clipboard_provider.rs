use crate::shared::errors::AppError;
use image::DynamicImage;

pub trait ClipboardProvider: Send + Sync {
    fn write_text(&self, text: &str) -> Result<(), AppError>;
    fn read_text(&self) -> Result<String, AppError>;
    fn read_image(&self) -> Result<Option<DynamicImage>, AppError>;
}
