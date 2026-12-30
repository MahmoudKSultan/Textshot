use crate::application::use_cases::capture_orchestrator::{
    record_history_if_enabled, CaptureRequest,
};
use crate::domain::models::{
    AppSnapshot, CaptureOutcome, ExtractionMode, LanguageInfo, ModelCatalogEntry,
    ShortcutBackendStatus,
};
use crate::infrastructure::ocr::model_manager::{
    delete_best_model, download_best_model, list_model_catalog,
};
use crate::presentation::events;
use crate::shared::config::AppSettings;
use crate::shared::errors::AppError;
use crate::AppState;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};

/// Helper: record outcome or error in authoritative `AppState` and emit typed events
/// (safe when WebView is destroyed in low-RAM background mode).
fn finalize_outcome(
    app: &AppHandle,
    state: &AppState,
    result: Result<CaptureOutcome, AppError>,
) -> Result<CaptureOutcome, AppError> {
    match result {
        Ok(outcome) => {
            *state.last_result.write() = Some(outcome.clone());
            *state.last_error.write() = None;

            let settings = state.settings.read().clone();
            if settings.history_enabled {
                let mut history = state.history.write();
                record_history_if_enabled(&state.config_store, &settings, &mut history, &outcome);
                let _ = app.emit(events::EVENT_HISTORY_UPDATED, history.clone());
            }

            let _ = app.emit(events::EVENT_OCR_RESULT, &outcome);
            Ok(outcome)
        }
        Err(AppError::CaptureCancelled) => {
            // Intentional user cancellation is NOT an error
            let _ = app.emit(events::EVENT_CAPTURE_CANCELLED, serde_json::json!({}));
            Err(AppError::CaptureCancelled)
        }
        Err(err) => {
            let payload = err.to_payload();
            *state.last_error.write() = Some(payload.clone());
            let _ = app.emit(events::EVENT_OCR_ERROR, &payload);
            Err(err)
        }
    }
}

/// Shared background trigger called by System Tray, Global Shortcuts, and Single-Instance CLI (`--capture`).
/// Never unminimizes or steals focus from the user's current application (fixes TS-003, TS-015).
pub fn spawn_background_capture(
    app: AppHandle,
    mode_override: Option<ExtractionMode>,
    from_clipboard: bool,
) {
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let settings = state.settings.read().clone();
        let _ = app.emit(
            events::EVENT_OCR_STARTED,
            serde_json::json!({ "background": true }),
        );

        let req = CaptureRequest {
            mode_override,
            triggered_from_background: true,
            ..Default::default()
        };

        let res = if from_clipboard {
            state.orchestrator.run_clipboard_image(&settings, req).await
        } else {
            state.orchestrator.run_interactive(&settings, req).await
        };

        match finalize_outcome(&app, &state, res) {
            Ok(_) => {
                let should_open = state.settings.read().open_window_after_capture;
                if should_open {
                    tracing::info!(
                        "Opening main window after background capture (setting enabled)"
                    );
                    crate::ensure_main_window(&app);
                }
            }
            Err(err) => {
                if !matches!(
                    err,
                    AppError::CaptureCancelled | AppError::CaptureInProgress
                ) {
                    tracing::warn!(code = err.code(), "Background capture failed: {}", err);
                }
            }
        }
    });
}

#[tauri::command]
pub async fn get_snapshot(state: tauri::State<'_, AppState>) -> Result<AppSnapshot, AppError> {
    let settings = state.settings.read().clone();
    let available_languages = state.ocr_registry.available_languages(&settings.ocr_engine);
    let shortcut_status = state
        .shortcuts
        .status(&settings.shortcuts, settings.gnome_shortcut_consent)
        .await;
    *state.shortcut_status.write() = shortcut_status.clone();

    Ok(AppSnapshot {
        settings,
        last_result: state.last_result.read().clone(),
        last_error: state.last_error.read().clone(),
        is_capturing: state.orchestrator.is_capturing(),
        shortcut_status,
        platform: state.platform.clone(),
        available_languages,
        history: state.history.read().clone(),
    })
}

#[tauri::command]
pub async fn capture_screen(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    language: Option<String>,
    mode: Option<ExtractionMode>,
    auto_copy: Option<bool>,
    additive: Option<bool>,
) -> Result<CaptureOutcome, AppError> {
    let settings = state.settings.read().clone();
    let _ = app.emit(
        events::EVENT_OCR_STARTED,
        serde_json::json!({ "background": false }),
    );

    // Optionally hide visible main window before interactive selection so TextShot doesn't occlude text
    let mut hid_main = false;
    if settings.hide_window_on_capture {
        if let Some(win) = app.get_webview_window("main") {
            if win.is_visible().unwrap_or(false)
                && !win.is_minimized().unwrap_or(false)
                && win.hide().is_ok()
            {
                hid_main = true;
                tokio::time::sleep(std::time::Duration::from_millis(160)).await;
            }
        }
    }

    let req = CaptureRequest {
        language_override: language,
        mode_override: mode,
        auto_copy_override: auto_copy,
        additive_override: additive,
        triggered_from_background: false,
    };

    let result = state.orchestrator.run_interactive(&settings, req).await;

    if hid_main {
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.show();
            let _ = win.set_focus();
        }
    }

    finalize_outcome(&app, &state, result)
}

#[tauri::command]
pub async fn capture_clipboard_image(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    language: Option<String>,
    mode: Option<ExtractionMode>,
) -> Result<CaptureOutcome, AppError> {
    let settings = state.settings.read().clone();
    let _ = app.emit(
        events::EVENT_OCR_STARTED,
        serde_json::json!({ "background": false }),
    );

    let req = CaptureRequest {
        language_override: language,
        mode_override: mode,
        ..Default::default()
    };

    let result = state.orchestrator.run_clipboard_image(&settings, req).await;
    finalize_outcome(&app, &state, result)
}

#[tauri::command]
pub async fn ocr_image_file(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    path: String,
    language: Option<String>,
    mode: Option<ExtractionMode>,
) -> Result<CaptureOutcome, AppError> {
    let file_path = PathBuf::from(&path);
    if !file_path.is_file() {
        return Err(AppError::InvalidInput(
            "Selected image file does not exist".to_string(),
        ));
    }
    let bytes = tokio::task::spawn_blocking(move || std::fs::read(&file_path))
        .await
        .map_err(|e| AppError::Internal(format!("File read task failed: {}", e)))?
        .map_err(|e| AppError::StorageError(format!("Failed to read image file: {}", e)))?;

    let settings = state.settings.read().clone();
    let _ = app.emit(
        events::EVENT_OCR_STARTED,
        serde_json::json!({ "background": false }),
    );

    let req = CaptureRequest {
        language_override: language,
        mode_override: mode,
        ..Default::default()
    };

    let result = state
        .orchestrator
        .run_image_bytes(bytes, &settings, req)
        .await;
    finalize_outcome(&app, &state, result)
}

#[tauri::command]
pub async fn ocr_image_bytes(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    bytes: Vec<u8>,
    language: Option<String>,
    mode: Option<ExtractionMode>,
) -> Result<CaptureOutcome, AppError> {
    let settings = state.settings.read().clone();
    let _ = app.emit(
        events::EVENT_OCR_STARTED,
        serde_json::json!({ "background": false }),
    );

    let req = CaptureRequest {
        language_override: language,
        mode_override: mode,
        ..Default::default()
    };

    let result = state
        .orchestrator
        .run_image_bytes(bytes, &settings, req)
        .await;
    finalize_outcome(&app, &state, result)
}

#[tauri::command]
pub async fn get_settings(state: tauri::State<'_, AppState>) -> Result<AppSettings, AppError> {
    Ok(state.settings.read().clone())
}

#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, AppError> {
    let validated = settings.validate_and_migrate()?;
    let prev = state.settings.read().clone();

    state.config_store.save_settings(&validated)?;
    *state.settings.write() = validated.clone();

    // Sync autostart if changed
    if validated.launch_at_startup != prev.launch_at_startup {
        if let Err(e) = state.autostart.set_enabled(validated.launch_at_startup) {
            tracing::warn!("Failed updating autostart: {}", e);
        }
    }

    // Sync global shortcuts if bindings or GNOME consent changed
    if validated.shortcuts != prev.shortcuts
        || validated.gnome_shortcut_consent != prev.gnome_shortcut_consent
    {
        match state
            .shortcuts
            .sync_bindings(&validated.shortcuts, validated.gnome_shortcut_consent)
            .await
        {
            Ok(status) => {
                *state.shortcut_status.write() = status.clone();
                let _ = app.emit(events::EVENT_SHORTCUT_STATUS, &status);
            }
            Err(e) => {
                tracing::warn!("Shortcut sync error: {}", e);
                return Err(e);
            }
        }
    }

    // If history was disabled, keep existing disk clean only on explicit Clear, or prune if limits shrank
    if validated.history_enabled
        && (validated.history_max_items != prev.history_max_items
            || validated.history_retention_days != prev.history_retention_days)
    {
        let mut hist = state.history.write();
        crate::shared::config::prune_history(
            &mut hist,
            validated.history_retention_days,
            validated.history_max_items,
        );
        let _ = state.config_store.save_history(&hist);
        let _ = app.emit(events::EVENT_HISTORY_UPDATED, hist.clone());
    }

    let _ = app.emit(events::EVENT_SETTINGS_UPDATED, &validated);
    Ok(validated)
}

#[tauri::command]
pub async fn enable_gnome_global_shortcut(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<ShortcutBackendStatus, AppError> {
    let mut updated = state.settings.read().clone();
    updated.gnome_shortcut_consent = true;
    updated.onboarding_completed = true;

    let status = state
        .shortcuts
        .sync_bindings(&updated.shortcuts, true)
        .await?;

    state.config_store.save_settings(&updated)?;
    *state.settings.write() = updated.clone();
    *state.shortcut_status.write() = status.clone();

    let _ = app.emit(events::EVENT_SETTINGS_UPDATED, &updated);
    let _ = app.emit(events::EVENT_SHORTCUT_STATUS, &status);
    Ok(status)
}

#[tauri::command]
pub async fn disable_global_shortcuts(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<ShortcutBackendStatus, AppError> {
    state.shortcuts.unregister_all().await?;
    let mut updated = state.settings.read().clone();
    updated.gnome_shortcut_consent = false;
    state.config_store.save_settings(&updated)?;
    *state.settings.write() = updated.clone();

    let status = state.shortcuts.status(&updated.shortcuts, false).await;
    *state.shortcut_status.write() = status.clone();
    let _ = app.emit(events::EVENT_SETTINGS_UPDATED, &updated);
    let _ = app.emit(events::EVENT_SHORTCUT_STATUS, &status);
    Ok(status)
}

#[tauri::command]
pub async fn list_languages(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<LanguageInfo>, AppError> {
    let pref = state.settings.read().ocr_engine.clone();
    Ok(state.ocr_registry.available_languages(&pref))
}

#[tauri::command]
pub async fn get_model_catalog() -> Result<Vec<ModelCatalogEntry>, AppError> {
    Ok(list_model_catalog(None))
}

#[tauri::command]
pub async fn download_language_model(code: String) -> Result<Vec<ModelCatalogEntry>, AppError> {
    tokio::task::spawn_blocking(move || download_best_model(&code, None))
        .await
        .map_err(|e| AppError::Internal(format!("Download task panicked: {}", e)))??;
    Ok(list_model_catalog(None))
}

#[tauri::command]
pub async fn delete_language_model(code: String) -> Result<Vec<ModelCatalogEntry>, AppError> {
    tokio::task::spawn_blocking(move || delete_best_model(&code, None))
        .await
        .map_err(|e| AppError::Internal(format!("Delete task panicked: {}", e)))??;
    Ok(list_model_catalog(None))
}

#[tauri::command]
pub async fn clear_history(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<(), AppError> {
    state.config_store.clear_history()?;
    state.history.write().clear();
    let _ = app.emit(
        events::EVENT_HISTORY_UPDATED,
        Vec::<crate::domain::models::OcrHistoryItem>::new(),
    );
    Ok(())
}

#[tauri::command]
pub async fn delete_history_item(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    let mut hist = state.history.write();
    hist.retain(|item| item.id != id);
    state.config_store.save_history(&hist)?;
    let _ = app.emit(events::EVENT_HISTORY_UPDATED, hist.clone());
    Ok(())
}

#[tauri::command]
pub async fn copy_text(app: AppHandle, text: String) -> Result<(), AppError> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    app.clipboard()
        .write_text(&text)
        .map_err(|e| AppError::ClipboardFailed(e.to_string()))
}
