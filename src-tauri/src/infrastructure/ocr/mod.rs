pub mod model_manager;
pub mod preprocess;
pub mod registry;

#[cfg(any(target_os = "linux", feature = "ocr-tesseract"))]
pub mod tesseract_engine;

#[cfg(target_os = "windows")]
pub mod windows_ocr_engine;

#[cfg(target_os = "macos")]
pub mod apple_vision_engine;
