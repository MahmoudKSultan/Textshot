pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;
pub mod shared;

use crate::application::interfaces::autostart_provider::AutostartProvider;
use crate::application::interfaces::shortcut_provider::GlobalShortcutProvider;
use crate::application::use_cases::capture_orchestrator::CaptureOrchestrator;
use crate::domain::models::{
    CaptureOutcome, ExtractionMode, OcrHistoryItem, PlatformInfo, ShortcutBackendStatus,
    ShortcutTier,
};
use crate::infrastructure::autostart::tauri_autostart_provider::TauriAutostartProvider;
use crate::infrastructure::clipboard::tauri_clipboard_provider::TauriClipboardProvider;
use crate::infrastructure::notifications::tauri_notification_provider::TauriNotificationProvider;
use crate::infrastructure::ocr::registry::OcrEngineRegistry;
use crate::infrastructure::platform::{
    default_capture_provider, default_shortcut_provider, detect_platform_info,
};
use crate::presentation::commands::capture::spawn_background_capture;
use crate::shared::config::{AppSettings, ConfigStore};
use crate::shared::errors::ErrorPayload;
use parking_lot::RwLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    AppHandle, Manager, RunEvent, WebviewWindowBuilder, WindowEvent,
};

pub struct AppState {
    pub config_store: ConfigStore,
    pub settings: RwLock<AppSettings>,
    pub last_result: RwLock<Option<CaptureOutcome>>,
    pub last_error: RwLock<Option<ErrorPayload>>,
    pub history: RwLock<Vec<OcrHistoryItem>>,
    pub shortcut_status: RwLock<ShortcutBackendStatus>,
    pub orchestrator: Arc<CaptureOrchestrator>,
    pub ocr_registry: Arc<OcrEngineRegistry>,
    pub shortcuts: Arc<dyn GlobalShortcutProvider>,
    pub autostart: Arc<dyn AutostartProvider>,
    pub platform: PlatformInfo,
    pub explicit_quit: AtomicBool,
}

/// Show existing `main` WebView window, or lazily recreate it if it was destroyed
/// for low-memory background tray mode (TS-018).
/// Always dispatches onto the UI/GTK main thread and handles GNOME Wayland
/// unminimize/raise reliably by remapping hidden/minimized surfaces.
pub fn ensure_main_window(app: &AppHandle) {
    let _ = tauri::Emitter::emit(
        app,
        presentation::events::EVENT_SHOW_WORKSPACE,
        serde_json::json!({}),
    );

    let app_handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = app_handle.get_webview_window("main") {
            #[cfg(target_os = "linux")]
            {
                let needs_remap = !window.is_visible().unwrap_or(false)
                    || window.is_minimized().unwrap_or(false)
                    || !window.is_focused().unwrap_or(false);
                if needs_remap {
                    // On GNOME Wayland, GTK3's deiconify (`unminimize`) is a no-op and
                    // `set_focus` on a background/minimized window is ignored by Mutter.
                    // Unmapping and remapping the `xdg_toplevel` preserves the WebView
                    // while bringing TextShot immediately to the front.
                    let _ = window.hide();
                    let win_clone = window.clone();
                    gtk::glib::timeout_add_local_once(
                        std::time::Duration::from_millis(45),
                        move || {
                            use gtk::prelude::GtkWindowExt;
                            let _ = win_clone.show();
                            let _ = win_clone.unminimize();
                            let _ = win_clone.set_focus();
                            if let Ok(gtk_win) = win_clone.gtk_window() {
                                gtk_win.present();
                            }
                        },
                    );
                    return;
                }
            }

            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
            return;
        }

        if let Some(win_cfg) = app_handle.config().app.windows.first().cloned() {
            match WebviewWindowBuilder::from_config(&app_handle, &win_cfg) {
                Ok(builder) => match builder.build() {
                    Ok(win) => {
                        let _ = win.show();
                        let _ = win.set_focus();
                        #[cfg(target_os = "linux")]
                        if let Ok(gtk_win) = win.gtk_window() {
                            use gtk::prelude::GtkWindowExt;
                            gtk_win.present();
                        }
                        tracing::info!(
                            "Lazily recreated main WebView window from background tray"
                        );
                    }
                    Err(e) => tracing::error!("Failed to build main window: {}", e),
                },
                Err(e) => tracing::error!("Failed to read main window config: {}", e),
            }
        }
    });
}

fn dispatch_cli_args(app: &AppHandle, args: &[String]) {
    if args.iter().any(|a| a == "--capture-code") {
        spawn_background_capture(app.clone(), Some(ExtractionMode::Code), false);
    } else if args.iter().any(|a| a == "--capture-clipboard") {
        spawn_background_capture(app.clone(), None, true);
    } else if args.iter().any(|a| a == "--capture") {
        spawn_background_capture(app.clone(), None, false);
    } else if args.iter().any(|a| a == "--show") || !args.iter().any(|a| a == "--hidden") {
        ensure_main_window(app);
    }
}

pub fn run() {
    // Fix TS-022: match `textshot_lib` crate target so default logging works out of the box.
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "textshot_lib=info,textshot=info".into()),
        )
        .init();

    let launch_args: Vec<String> = std::env::args().collect();

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            tracing::info!("Single-instance IPC received args: {:?}", args);
            dispatch_cli_args(app, &args);
        }))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(move |app| {
            let handle = app.handle().clone();

            let config_dir = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| ConfigStore::default_config_dir());
            let config_store = ConfigStore::new(config_dir);
            let settings = config_store.load_settings();
            let history = if settings.history_enabled {
                config_store
                    .load_history(settings.history_retention_days, settings.history_max_items)
            } else {
                Vec::new()
            };

            let ocr_registry = Arc::new(OcrEngineRegistry::with_defaults());
            let platform = detect_platform_info(
                ocr_registry.default_engine_id(),
                ocr_registry.available_engine_ids(),
            );

            tracing::info!(
                version = %platform.app_version,
                os = %platform.os,
                display = %platform.display_server,
                de = %platform.desktop_environment,
                engine = %platform.default_engine,
                "TextShot starting"
            );

            let capture_provider = default_capture_provider();
            let clipboard_provider = Arc::new(TauriClipboardProvider::new(handle.clone()));
            let notification_provider = Arc::new(TauriNotificationProvider::new(handle.clone()));
            let autostart_provider = Arc::new(TauriAutostartProvider::new(handle.clone()));

            let orchestrator = Arc::new(CaptureOrchestrator::new(
                capture_provider,
                Arc::clone(&ocr_registry),
                clipboard_provider,
                notification_provider,
            ));

            let cb_handle = handle.clone();
            let shortcut_cb: Arc<dyn Fn(&str) + Send + Sync> =
                Arc::new(move |action_id: &str| match action_id {
                    "capture_code" => {
                        spawn_background_capture(
                            cb_handle.clone(),
                            Some(ExtractionMode::Code),
                            false,
                        );
                    }
                    "capture_clipboard" => {
                        spawn_background_capture(cb_handle.clone(), None, true);
                    }
                    _ => {
                        spawn_background_capture(cb_handle.clone(), None, false);
                    }
                });
            let shortcuts = default_shortcut_provider(handle.clone(), shortcut_cb);

            let initial_shortcut_status = ShortcutBackendStatus {
                tier: ShortcutTier::Disabled,
                active: false,
                needs_user_consent: false,
                registered_capture: None,
                registered_capture_code: None,
                message: "Initializing global shortcuts...".to_string(),
                manual_cli_command: "textshot --capture".to_string(),
            };

            let start_hidden = settings.start_hidden || launch_args.iter().any(|a| a == "--hidden");
            let low_mem_bg = settings.low_memory_background;
            let initial_bindings = settings.shortcuts.clone();
            let initial_gnome_consent = settings.gnome_shortcut_consent;

            app.manage(AppState {
                config_store,
                settings: RwLock::new(settings),
                last_result: RwLock::new(None),
                last_error: RwLock::new(None),
                history: RwLock::new(history),
                shortcut_status: RwLock::new(initial_shortcut_status),
                orchestrator,
                ocr_registry,
                shortcuts: Arc::clone(&shortcuts),
                autostart: autostart_provider,
                platform,
                explicit_quit: AtomicBool::new(false),
            });

            // Build enriched System Tray menu (zero unwrap panics — fixes TS-029)
            let capture_item =
                MenuItemBuilder::with_id("capture", "Capture Screen Text").build(app)?;
            let capture_code_item =
                MenuItemBuilder::with_id("capture_code", "Capture Code (Preserve Indent)")
                    .build(app)?;
            let capture_clip_item =
                MenuItemBuilder::with_id("capture_clipboard", "OCR Clipboard Image").build(app)?;
            let show_item = MenuItemBuilder::with_id("show", "Show TextShot").build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit", "Quit").build(app)?;

            let menu = MenuBuilder::new(app)
                .item(&capture_item)
                .item(&capture_code_item)
                .item(&capture_clip_item)
                .separator()
                .item(&show_item)
                .separator()
                .item(&quit_item)
                .build()?;

            let mut tray_builder = TrayIconBuilder::new().tooltip("TextShot").menu(&menu);
            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "capture" => {
                        // Never raise/focus window before capture (fixes TS-015)
                        spawn_background_capture(app.clone(), None, false);
                    }
                    "capture_code" => {
                        spawn_background_capture(app.clone(), Some(ExtractionMode::Code), false);
                    }
                    "capture_clipboard" => {
                        spawn_background_capture(app.clone(), None, true);
                    }
                    "show" => {
                        ensure_main_window(app);
                    }
                    "quit" => {
                        if let Some(state) = app.try_state::<AppState>() {
                            state.explicit_quit.store(true, Ordering::SeqCst);
                        }
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            // Handle --hidden or --capture launch flags
            let is_capture_launch = launch_args.iter().any(|a| {
                matches!(
                    a.as_str(),
                    "--capture" | "--capture-code" | "--capture-clipboard"
                )
            });

            if start_hidden || is_capture_launch {
                if let Some(win) = app.get_webview_window("main") {
                    if low_mem_bg {
                        let _ = win.close();
                    } else {
                        let _ = win.hide();
                    }
                }
            }

            if is_capture_launch {
                dispatch_cli_args(&handle, &launch_args);
            }

            // Register global shortcuts asynchronously on startup
            let sc_handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                let state = sc_handle.state::<AppState>();
                match state
                    .shortcuts
                    .sync_bindings(&initial_bindings, initial_gnome_consent)
                    .await
                {
                    Ok(status) => {
                        *state.shortcut_status.write() = status.clone();
                        let _ = tauri::Emitter::emit(
                            &sc_handle,
                            presentation::events::EVENT_SHORTCUT_STATUS,
                            &status,
                        );
                    }
                    Err(e) => {
                        tracing::warn!("Initial global shortcut registration failed: {}", e);
                    }
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                if let Some(state) = app.try_state::<AppState>() {
                    if state.explicit_quit.load(Ordering::SeqCst) {
                        return;
                    }
                    let settings = state.settings.read().clone();
                    if settings.close_to_tray {
                        if settings.low_memory_background {
                            // Allow WebView window destruction to reclaim ~350 MB WebKitGTK RAM;
                            // RunEvent::ExitRequested keeps the lightweight Rust tray daemon alive (TS-018).
                            tracing::info!(
                                "Destroying WebView on close to tray (low-memory background mode)"
                            );
                        } else {
                            api.prevent_close();
                            let _ = window.hide();
                            tracing::info!("Hid main window to tray");
                        }
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            presentation::commands::capture::get_snapshot,
            presentation::commands::capture::capture_screen,
            presentation::commands::capture::capture_clipboard_image,
            presentation::commands::capture::ocr_image_file,
            presentation::commands::capture::ocr_image_bytes,
            presentation::commands::capture::get_settings,
            presentation::commands::capture::update_settings,
            presentation::commands::capture::enable_gnome_global_shortcut,
            presentation::commands::capture::disable_global_shortcuts,
            presentation::commands::capture::list_languages,
            presentation::commands::capture::get_model_catalog,
            presentation::commands::capture::download_language_model,
            presentation::commands::capture::delete_language_model,
            presentation::commands::capture::clear_history,
            presentation::commands::capture::delete_history_item,
            presentation::commands::capture::copy_text,
        ]);

    let app = match builder.build(tauri::generate_context!()) {
        Ok(app) => app,
        Err(e) => {
            tracing::error!("Failed to build Tauri application: {}", e);
            return;
        }
    };

    app.run(|app_handle, event| {
        if let RunEvent::ExitRequested { api, .. } = event {
            if let Some(state) = app_handle.try_state::<AppState>() {
                let explicit = state.explicit_quit.load(Ordering::SeqCst);
                let close_to_tray = state.settings.read().close_to_tray;
                if !explicit && close_to_tray {
                    api.prevent_exit();
                }
            }
        }
    });
}
