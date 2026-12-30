use crate::application::interfaces::notification_provider::NotificationProvider;
use crate::shared::errors::AppError;
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

pub struct TauriNotificationProvider {
    app: AppHandle,
}

impl TauriNotificationProvider {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl NotificationProvider for TauriNotificationProvider {
    fn notify(&self, title: &str, body: &str) -> Result<(), AppError> {
        self.app
            .notification()
            .builder()
            .title(title)
            .body(body)
            .show()
            .map_err(|e| AppError::Internal(format!("Notification failed: {}", e)))
    }
}
