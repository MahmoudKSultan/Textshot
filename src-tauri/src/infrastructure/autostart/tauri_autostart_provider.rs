use crate::application::interfaces::autostart_provider::AutostartProvider;
use crate::shared::errors::AppError;
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

pub struct TauriAutostartProvider {
    app: AppHandle,
}

impl TauriAutostartProvider {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl AutostartProvider for TauriAutostartProvider {
    fn is_enabled(&self) -> Result<bool, AppError> {
        self.app
            .autolaunch()
            .is_enabled()
            .map_err(|e| AppError::Internal(format!("Autostart query failed: {}", e)))
    }

    fn set_enabled(&self, enabled: bool) -> Result<(), AppError> {
        if enabled {
            self.app
                .autolaunch()
                .enable()
                .map_err(|e| AppError::Internal(format!("Autostart enable failed: {}", e)))
        } else {
            self.app
                .autolaunch()
                .disable()
                .map_err(|e| AppError::Internal(format!("Autostart disable failed: {}", e)))
        }
    }
}
