#![cfg(target_os = "windows")]

use crate::application::interfaces::shortcut_provider::GlobalShortcutProvider;
use crate::domain::models::{ShortcutBackendStatus, ShortcutBindings, ShortcutTier};
use crate::shared::errors::AppError;
use async_trait::async_trait;
use std::sync::Arc;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::GlobalShortcutExt;

pub type ShortcutCallback = Arc<dyn Fn(&str) + Send + Sync>;

pub struct WindowsGlobalShortcutProvider {
    app: AppHandle,
    callback: ShortcutCallback,
}

impl WindowsGlobalShortcutProvider {
    pub fn new(app: AppHandle, callback: ShortcutCallback) -> Self {
        Self { app, callback }
    }
}

#[async_trait]
impl GlobalShortcutProvider for WindowsGlobalShortcutProvider {
    async fn sync_bindings(
        &self,
        bindings: &ShortcutBindings,
        _gnome_consent: bool,
    ) -> Result<ShortcutBackendStatus, AppError> {
        let mgr = self.app.global_shortcut();
        let _ = mgr.unregister_all();

        let mut reg_capture = None;
        let mut reg_code = None;

        if !bindings.capture.trim().is_empty() {
            let cb = Arc::clone(&self.callback);
            let spec = bindings.capture.clone();
            mgr.on_shortcut(spec.as_str(), move |_app, _sc, event| {
                if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                    cb("capture");
                }
            })
            .map_err(|e| AppError::ShortcutConflict(format!("{}: {}", spec, e)))?;
            reg_capture = Some(spec);
        }

        if !bindings.capture_code.trim().is_empty() {
            let cb = Arc::clone(&self.callback);
            let spec = bindings.capture_code.clone();
            if mgr
                .on_shortcut(spec.as_str(), move |_app, _sc, event| {
                    if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        cb("capture_code");
                    }
                })
                .is_ok()
            {
                reg_code = Some(spec);
            }
        }

        Ok(ShortcutBackendStatus {
            tier: ShortcutTier::NativeGlobalShortcut,
            active: reg_capture.is_some(),
            needs_user_consent: false,
            registered_capture: reg_capture,
            registered_capture_code: reg_code,
            message: "Global shortcuts active via Windows RegisterHotKey.".to_string(),
            manual_cli_command: "textshot.exe --capture".to_string(),
        })
    }

    async fn unregister_all(&self) -> Result<(), AppError> {
        let _ = self.app.global_shortcut().unregister_all();
        Ok(())
    }

    async fn status(
        &self,
        bindings: &ShortcutBindings,
        _gnome_consent: bool,
    ) -> ShortcutBackendStatus {
        ShortcutBackendStatus {
            tier: ShortcutTier::NativeGlobalShortcut,
            active: !bindings.capture.is_empty(),
            needs_user_consent: false,
            registered_capture: Some(bindings.capture.clone()),
            registered_capture_code: Some(bindings.capture_code.clone()),
            message: "Global shortcuts active via Windows RegisterHotKey.".to_string(),
            manual_cli_command: "textshot.exe --capture".to_string(),
        }
    }
}
