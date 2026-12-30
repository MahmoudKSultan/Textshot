use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Structured, user-safe error payload returned across Tauri IPC and emitted in events.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ErrorPayload {
    pub code: String,
    pub message: String,
    pub remediation: Option<String>,
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Capture was cancelled by user")]
    CaptureCancelled,

    #[error("A capture is already in progress")]
    CaptureInProgress,

    #[error("Screen capture failed: {0}")]
    ScreenCaptureFailed(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("No text detected in the selected image")]
    NoTextDetected,

    #[error("OCR language pack unavailable: {0}")]
    MissingLanguagePack(String),

    #[error("OCR processing failed: {0}")]
    OcrFailed(String),

    #[error("Clipboard operation failed: {0}")]
    ClipboardFailed(String),

    #[error("No image found in system clipboard")]
    ClipboardNoImage,

    #[error("Global shortcut conflict: {0}")]
    ShortcutConflict(String),

    #[error("Global shortcut unavailable on this desktop: {0}")]
    ShortcutUnavailable(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Storage error: {0}")]
    StorageError(String),

    #[error("Model download failed: {0}")]
    NetworkError(String),

    #[error("Model checksum verification failed: {0}")]
    ChecksumMismatch(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::CaptureCancelled => "CAPTURE_CANCELLED",
            Self::CaptureInProgress => "CAPTURE_IN_PROGRESS",
            Self::ScreenCaptureFailed(_) => "SCREEN_CAPTURE_FAILED",
            Self::PermissionDenied(_) => "PERMISSION_DENIED",
            Self::NoTextDetected => "NO_TEXT_DETECTED",
            Self::MissingLanguagePack(_) => "MISSING_LANGUAGE_PACK",
            Self::OcrFailed(_) => "OCR_FAILED",
            Self::ClipboardFailed(_) => "CLIPBOARD_FAILED",
            Self::ClipboardNoImage => "CLIPBOARD_NO_IMAGE",
            Self::ShortcutConflict(_) => "SHORTCUT_CONFLICT",
            Self::ShortcutUnavailable(_) => "SHORTCUT_UNAVAILABLE",
            Self::InvalidInput(_) => "INVALID_INPUT",
            Self::StorageError(_) => "STORAGE_ERROR",
            Self::NetworkError(_) => "NETWORK_ERROR",
            Self::ChecksumMismatch(_) => "CHECKSUM_MISMATCH",
            Self::Internal(_) => "INTERNAL_ERROR",
        }
    }

    pub fn remediation(&self) -> Option<String> {
        match self {
            Self::CaptureCancelled | Self::CaptureInProgress => None,
            Self::ScreenCaptureFailed(_) => Some(
                "Ensure your desktop screenshot portal or utility is available and try again."
                    .to_string(),
            ),
            Self::PermissionDenied(_) => Some(
                "Grant Screen Recording / Portal permission in your OS privacy settings and retry."
                    .to_string(),
            ),
            Self::NoTextDetected => Some(
                "Select a region with clearer, larger text or verify the selected OCR language."
                    .to_string(),
            ),
            Self::MissingLanguagePack(lang) => Some(format!(
                "Download the '{}' high-accuracy model in Settings -> OCR, or install the system Tesseract pack.",
                lang
            )),
            Self::OcrFailed(_) => Some(
                "Verify Tesseract is installed or switch OCR engine in Settings -> OCR.".to_string(),
            ),
            Self::ClipboardFailed(_) => Some(
                "Copy the text manually using the Copy button in the preview panel.".to_string(),
            ),
            Self::ClipboardNoImage => Some(
                "Copy an image or screenshot to your clipboard first, then run Clipboard OCR."
                    .to_string(),
            ),
            Self::ShortcutConflict(_) => Some(
                "Choose a different shortcut combination in Settings -> Shortcuts.".to_string(),
            ),
            Self::ShortcutUnavailable(_) => Some(
                "On Wayland compositors without GlobalShortcuts portal, bind your compositor shortcut to `textshot --capture`."
                    .to_string(),
            ),
            Self::InvalidInput(_) => Some("Check the provided input value and try again.".to_string()),
            Self::StorageError(_) => Some("Verify TextShot has write access to your user configuration directory.".to_string()),
            Self::NetworkError(_) => Some("Check your internet connection and retry the optional model download.".to_string()),
            Self::ChecksumMismatch(_) => Some("The downloaded model did not match its verified SHA-256 checksum and was discarded.".to_string()),
            Self::Internal(_) => Some("Restart TextShot if the issue persists.".to_string()),
        }
    }

    pub fn to_payload(&self) -> ErrorPayload {
        ErrorPayload {
            code: self.code().to_string(),
            message: self.to_string(),
            remediation: self.remediation(),
        }
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.to_payload().serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_serializes_as_structured_payload() {
        let err = AppError::MissingLanguagePack("ara".to_string());
        let val = serde_json::to_value(&err).expect("serialize error");
        assert_eq!(val["code"], "MISSING_LANGUAGE_PACK");
        assert!(val["message"].as_str().unwrap_or("").contains("ara"));
        assert!(val["remediation"].as_str().is_some());
    }

    #[test]
    fn cancel_has_no_alarming_remediation() {
        let err = AppError::CaptureCancelled;
        assert_eq!(err.code(), "CAPTURE_CANCELLED");
        assert!(err.remediation().is_none());
    }
}
