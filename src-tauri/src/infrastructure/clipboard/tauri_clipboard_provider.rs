use crate::application::interfaces::clipboard_provider::ClipboardProvider;
use crate::shared::errors::AppError;
use image::{DynamicImage, RgbImage, RgbaImage};
use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;

pub struct TauriClipboardProvider {
    app: AppHandle,
}

impl TauriClipboardProvider {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }

    /// On GNOME Wayland, `arboard` (`wl-clipboard-rs`) fails because Mutter does not implement
    /// `zwlr_data_control_manager_v1`. Reading via GTK3's `gtk::Clipboard` on the main thread
    /// uses standard Wayland `wl_data_device` / X11 selection and reads GNOME screenshots natively.
    #[cfg(target_os = "linux")]
    fn read_image_gtk_fallback(&self) -> Result<Option<DynamicImage>, AppError> {
        let (tx, rx) = std::sync::mpsc::channel::<Option<DynamicImage>>();
        self.app
            .run_on_main_thread(move || {
                let result = (|| -> Option<DynamicImage> {
                    let cb = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
                    let pixbuf = cb.wait_for_image()?;
                    let w = pixbuf.width() as u32;
                    let h = pixbuf.height() as u32;
                    let rowstride = pixbuf.rowstride() as usize;
                    let n_channels = pixbuf.n_channels() as usize;
                    let has_alpha = pixbuf.has_alpha();
                    // SAFETY: We copy pixel bytes immediately before dropping `pixbuf` on main thread.
                    let raw = unsafe { pixbuf.pixels() };

                    if has_alpha && n_channels >= 4 {
                        let mut tight = Vec::with_capacity((w * h * 4) as usize);
                        for y in 0..(h as usize) {
                            let row_start = y * rowstride;
                            let row_end = row_start + (w as usize) * 4;
                            if row_end <= raw.len() {
                                tight.extend_from_slice(&raw[row_start..row_end]);
                            }
                        }
                        RgbaImage::from_raw(w, h, tight).map(DynamicImage::ImageRgba8)
                    } else if n_channels >= 3 {
                        let mut tight = Vec::with_capacity((w * h * 3) as usize);
                        for y in 0..(h as usize) {
                            let row_start = y * rowstride;
                            let row_end = row_start + (w as usize) * 3;
                            if row_end <= raw.len() {
                                tight.extend_from_slice(&raw[row_start..row_end]);
                            }
                        }
                        RgbImage::from_raw(w, h, tight).map(DynamicImage::ImageRgb8)
                    } else {
                        None
                    }
                })();
                let _ = tx.send(result);
            })
            .map_err(|e| {
                AppError::ClipboardFailed(format!("GTK main-thread dispatch failed: {}", e))
            })?;

        rx.recv_timeout(std::time::Duration::from_secs(3))
            .map_err(|_| AppError::ClipboardFailed("Timed out reading clipboard image".to_string()))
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
        if let Ok(img) = self.app.clipboard().read_image() {
            let w = img.width();
            let h = img.height();
            let rgba = img.rgba().to_vec();
            if let Some(buf) = RgbaImage::from_raw(w, h, rgba) {
                return Ok(Some(DynamicImage::ImageRgba8(buf)));
            }
        }

        #[cfg(target_os = "linux")]
        {
            self.read_image_gtk_fallback()
        }

        #[cfg(not(target_os = "linux"))]
        {
            Ok(None)
        }
    }
}
