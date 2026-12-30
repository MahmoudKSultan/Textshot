#![cfg(target_os = "windows")]

use crate::application::interfaces::capture_provider::ScreenCaptureProvider;
use crate::shared::errors::AppError;
use async_trait::async_trait;
use image::DynamicImage;
use std::io::Cursor;

pub struct WindowsScreenCaptureProvider;

impl WindowsScreenCaptureProvider {
    pub fn new() -> Self {
        Self
    }

    /// Capture primary or active monitor using `xcap` (respects physical pixels across HiDPI monitors).
    fn capture_primary_monitor_png() -> Result<Vec<u8>, AppError> {
        let monitors = xcap::Monitor::all().map_err(|e| {
            AppError::ScreenCaptureFailed(format!("Monitor enumeration failed: {}", e))
        })?;
        let target = monitors
            .into_iter()
            .find(|m| m.is_primary())
            .or_else(|| xcap::Monitor::all().ok().and_then(|m| m.into_iter().next()))
            .ok_or_else(|| AppError::ScreenCaptureFailed("No monitor detected".to_string()))?;

        let rgba = target
            .capture_image()
            .map_err(|e| AppError::ScreenCaptureFailed(format!("Monitor capture failed: {}", e)))?;
        let mut out = Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(rgba)
            .write_to(&mut out, image::ImageFormat::Png)
            .map_err(|e| AppError::ScreenCaptureFailed(format!("PNG encode failed: {}", e)))?;
        Ok(out.into_inner())
    }
}

impl Default for WindowsScreenCaptureProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ScreenCaptureProvider for WindowsScreenCaptureProvider {
    async fn capture_interactive(&self) -> Result<Vec<u8>, AppError> {
        tokio::task::spawn_blocking(Self::capture_primary_monitor_png)
            .await
            .map_err(|e| AppError::Internal(format!("Windows capture task panicked: {}", e)))?
    }
}
