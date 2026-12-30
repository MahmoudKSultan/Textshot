#![cfg(target_os = "macos")]

use crate::application::interfaces::capture_provider::ScreenCaptureProvider;
use crate::shared::errors::AppError;
use crate::shared::utils::private_runtime_dir;
use async_trait::async_trait;
use std::fs;
use std::process::Command;

pub struct MacOsScreenCaptureProvider;

impl MacOsScreenCaptureProvider {
    pub fn new() -> Self {
        Self
    }

    /// Uses macOS's native `/usr/sbin/screencapture -i -x <private_tmp>` which automatically
    /// handles Retina 2x scaling, multi-monitor Spaces, notch cutouts, and Escape cancellation.
    fn capture_native_interactive() -> Result<Vec<u8>, AppError> {
        let dir = private_runtime_dir()?;
        let tmp = tempfile::Builder::new()
            .prefix("cap_")
            .suffix(".png")
            .tempfile_in(&dir)
            .map_err(|e| AppError::ScreenCaptureFailed(format!("Temp file error: {}", e)))?;
        let out_path = tmp.path().to_path_buf();

        let status = Command::new("/usr/sbin/screencapture")
            .arg("-i")
            .arg("-x")
            .arg(&out_path)
            .status()
            .map_err(|e| AppError::ScreenCaptureFailed(format!("screencapture failed: {}", e)))?;

        if !status.success() {
            return Err(AppError::CaptureCancelled);
        }

        let bytes = fs::read(&out_path).unwrap_or_default();
        if bytes.len() < 32 {
            // User pressed Escape in screencapture overlay
            return Err(AppError::CaptureCancelled);
        }
        Ok(bytes)
    }
}

impl Default for MacOsScreenCaptureProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ScreenCaptureProvider for MacOsScreenCaptureProvider {
    async fn capture_interactive(&self) -> Result<Vec<u8>, AppError> {
        tokio::task::spawn_blocking(Self::capture_native_interactive)
            .await
            .map_err(|e| AppError::Internal(format!("macOS capture task panicked: {}", e)))?
    }
}
