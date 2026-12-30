use crate::shared::errors::AppError;
use async_trait::async_trait;

#[async_trait]
pub trait ScreenCaptureProvider: Send + Sync {
    /// Launch interactive region selection and return encoded image bytes (PNG/etc.).
    /// Must return `Err(AppError::CaptureCancelled)` when the user dismisses selection.
    async fn capture_interactive(&self) -> Result<Vec<u8>, AppError>;

    /// Check whether OS screen capture permissions are currently granted.
    fn has_permission(&self) -> bool {
        true
    }
}
