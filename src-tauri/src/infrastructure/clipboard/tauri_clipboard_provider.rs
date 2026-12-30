use crate::application::interfaces::clipboard_provider::ClipboardProvider;
use crate::shared::errors::AppError;
use image::{DynamicImage, RgbaImage};
use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;

pub struct TauriClipboardProvider {
    app: AppHandle,
}

impl TauriClipboardProvider {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl ClipboardProvider for TauriClipboardProvider {
    fn write_text(&self, text: &str) -> Result<(), AppError> {
        self.app
            .clipboard()
            .write_text(text)
            .map_err(|e| AppError::ClipboardFailed(e.to_string()))
    }

    fn read_text(&self) -> Result<String, AppError> {
        self.app
            .clipboard()
            .read_text()
            .map_err(|e| AppError::ClipboardFailed(e.to_string()))
    }

    fn read_image(&self) -> Result<Option<DynamicImage>, AppError> {
        match self.app.clipboard().read_image() {
            Ok(img) => {
                let w = img.width();
                let h = img.height();
                let rgba = img.rgba().to_vec();
                let buf = RgbaImage::from_raw(w, h, rgba).ok_or_else(|| {
                    AppError::ClipboardFailed("Invalid clipboard image dimensions".to_string())
                })?;
                Ok(Some(DynamicImage::ImageRgba8(buf)))
            }
            Err(_) => Ok(None),
        }
    }
}
