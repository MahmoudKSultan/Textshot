#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "macos")]
pub mod macos;

use crate::application::interfaces::capture_provider::ScreenCaptureProvider;
use crate::application::interfaces::shortcut_provider::GlobalShortcutProvider;
use crate::domain::models::PlatformInfo;
use std::sync::Arc;
use tauri::AppHandle;

pub fn default_capture_provider() -> Arc<dyn ScreenCaptureProvider> {
    #[cfg(target_os = "linux")]
    {
        Arc::new(linux::capture::LinuxScreenCaptureProvider::new())
    }
    #[cfg(target_os = "windows")]
    {
        Arc::new(windows::capture::WindowsScreenCaptureProvider::new())
    }
    #[cfg(target_os = "macos")]
    {
        Arc::new(macos::capture::MacOsScreenCaptureProvider::new())
    }
}

pub fn default_shortcut_provider(
    app: AppHandle,
    callback: Arc<dyn Fn(&str) + Send + Sync>,
) -> Arc<dyn GlobalShortcutProvider> {
    #[cfg(target_os = "linux")]
    {
        Arc::new(linux::shortcuts::LinuxGlobalShortcutProvider::new(
            app, callback,
        ))
    }
    #[cfg(target_os = "windows")]
    {
        Arc::new(windows::shortcuts::WindowsGlobalShortcutProvider::new(
            app, callback,
        ))
    }
    #[cfg(target_os = "macos")]
    {
        Arc::new(macos::shortcuts::MacOsGlobalShortcutProvider::new(
            app, callback,
        ))
    }
}

pub fn detect_platform_info(
    default_engine: String,
    available_engines: Vec<String>,
) -> PlatformInfo {
    #[cfg(target_os = "linux")]
    let (display_server, desktop_environment) = (
        std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| {
            if std::env::var("WAYLAND_DISPLAY").is_ok() {
                "wayland".to_string()
            } else {
                "x11".to_string()
            }
        }),
        std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Linux".to_string()),
    );

    #[cfg(target_os = "windows")]
    let (display_server, desktop_environment) = ("win32".to_string(), "Windows".to_string());

    #[cfg(target_os = "macos")]
    let (display_server, desktop_environment) = ("quartz".to_string(), "macOS".to_string());

    PlatformInfo {
        os: std::env::consts::OS.to_string(),
        display_server,
        desktop_environment,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        tray_supported: true,
        screen_permission_granted: true,
        default_engine,
        available_engines,
    }
}
