use crate::application::interfaces::notification_provider::NotificationProvider;
use crate::shared::errors::AppError;
use tauri::AppHandle;

pub struct TauriNotificationProvider {
    app: AppHandle,
}

impl TauriNotificationProvider {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl NotificationProvider for TauriNotificationProvider {
    #[cfg(target_os = "linux")]
    fn notify(&self, title: &str, body: &str) -> Result<(), AppError> {
        let title_owned = title.to_string();
        let body_owned = body.to_string();
        let app = self.app.clone();

        // Spawn a lightweight background thread so clicking the GNOME/KDE popup banner
        // (default action) immediately opens/focuses TextShot without blocking OCR return.
        std::thread::Builder::new()
            .name("textshot-notify-click".to_string())
            .spawn(move || {
                let res = notify_rust::Notification::new()
                    .appname("TextShot")
                    .summary(&title_owned)
                    .body(&body_owned)
                    .icon("textshot")
                    .action("default", "Open TextShot")
                    .timeout(notify_rust::Timeout::Milliseconds(5000))
                    .show();

                match res {
                    Ok(handle) => {
                        handle.wait_for_action(|action| {
                            if action == "default" {
                                tracing::info!("Notification clicked — opening TextShot window");
                                crate::ensure_main_window(&app);
                            }
                        });
                    }
                    Err(e) => {
                        tracing::warn!("Linux clickable notification failed: {}", e);
                    }
                }
            })
            .map_err(|e| {
                AppError::Internal(format!("Failed to spawn notification thread: {}", e))
            })?;

        Ok(())
    }

    #[cfg(not(target_os = "linux"))]
    fn notify(&self, title: &str, body: &str) -> Result<(), AppError> {
        use tauri_plugin_notification::NotificationExt;
        self.app
            .notification()
            .builder()
            .title(title)
            .body(body)
            .show()
            .map_err(|e| AppError::Internal(format!("Notification failed: {}", e)))
    }
}
