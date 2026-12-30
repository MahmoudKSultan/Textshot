use crate::application::interfaces::capture_provider::ScreenCaptureProvider;
use crate::shared::errors::AppError;
use crate::shared::utils::private_runtime_dir;
use async_trait::async_trait;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct LinuxScreenCaptureProvider;

impl LinuxScreenCaptureProvider {
    pub fn new() -> Self {
        Self
    }

    fn resolve_system_binary(name: &str) -> Option<PathBuf> {
        for dir in ["/usr/bin", "/bin", "/usr/local/bin"] {
            let candidate = Path::new(dir).join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    }

    async fn capture_via_portal() -> Result<Vec<u8>, PortalOutcome> {
        use ashpd::desktop::screenshot::Screenshot;
        use ashpd::desktop::ResponseError;

        let request = Screenshot::request()
            .interactive(true)
            .modal(true)
            .send()
            .await
            .map_err(|e| {
                tracing::warn!("XDG Screenshot portal request failed: {:?}", e);
                PortalOutcome::Unavailable(format!("{:?}", e))
            })?;

        let response = match request.response() {
            Ok(resp) => resp,
            Err(ashpd::Error::Response(ResponseError::Cancelled)) => {
                tracing::info!("User cancelled interactive screenshot portal");
                return Err(PortalOutcome::Cancelled);
            }
            Err(ashpd::Error::Response(ResponseError::Other)) => {
                return Err(PortalOutcome::PermissionDenied);
            }
            Err(e) => {
                tracing::warn!("XDG Screenshot portal response error: {:?}", e);
                return Err(PortalOutcome::Unavailable(format!("{:?}", e)));
            }
        };

        let path = response.uri().to_file_path().map_err(|_| {
            PortalOutcome::Unavailable(format!("Non-file URI returned: {}", response.uri()))
        })?;

        let bytes = fs::read(&path).map_err(|e| {
            PortalOutcome::Unavailable(format!("Failed reading portal screenshot: {}", e))
        })?;

        if let Err(e) = fs::remove_file(&path) {
            tracing::warn!("Failed removing portal temp screenshot: {}", e);
        }

        if bytes.len() < 32 {
            return Err(PortalOutcome::Cancelled);
        }

        Ok(bytes)
    }

    /// Non-portal CLI fallback using private `$XDG_RUNTIME_DIR/textshot` (mode 0700)
    /// and randomized `tempfile` (mode 0600, auto-deleted on Drop — fixes TS-013).
    fn capture_via_cli_fallback() -> Result<Vec<u8>, AppError> {
        let runtime_dir = private_runtime_dir()?;
        let tmp = tempfile::Builder::new()
            .prefix("cap_")
            .suffix(".png")
            .tempfile_in(&runtime_dir)
            .map_err(|e| {
                AppError::ScreenCaptureFailed(format!("Temp file creation failed: {}", e))
            })?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = tmp
                .as_file()
                .set_permissions(fs::Permissions::from_mode(0o600));
        }

        let out_path = tmp.path().to_path_buf();
        let out_str = out_path.to_string_lossy().to_string();

        // 1. wlroots Wayland: grim + slurp
        if std::env::var("WAYLAND_DISPLAY").is_ok() {
            if let (Some(slurp), Some(grim)) = (
                Self::resolve_system_binary("slurp"),
                Self::resolve_system_binary("grim"),
            ) {
                let geom = Command::new(slurp).output().ok();
                if let Some(g) = geom {
                    if !g.status.success() {
                        return Err(AppError::CaptureCancelled);
                    }
                    let region = String::from_utf8_lossy(&g.stdout).trim().to_string();
                    if region.is_empty() {
                        return Err(AppError::CaptureCancelled);
                    }
                    let status = Command::new(grim)
                        .arg("-g")
                        .arg(&region)
                        .arg(&out_str)
                        .status()
                        .map_err(|e| AppError::ScreenCaptureFailed(e.to_string()))?;
                    if status.success() {
                        let bytes = fs::read(&out_path)
                            .map_err(|e| AppError::ScreenCaptureFailed(e.to_string()))?;
                        if bytes.len() > 32 {
                            return Ok(bytes);
                        }
                    }
                }
            }
        }

        // 2. Desktop-native screenshot utilities (absolute path lookup, no shell)
        let candidates: &[(&str, Vec<String>)] = &[
            (
                "spectacle",
                vec![
                    "-b".into(),
                    "-n".into(),
                    "-r".into(),
                    "-o".into(),
                    out_str.clone(),
                ],
            ),
            (
                "gnome-screenshot",
                vec!["--area".into(), format!("--file={}", out_str)],
            ),
            (
                "mate-screenshot",
                vec!["--area".into(), format!("--file={}", out_str)],
            ),
            (
                "xfce4-screenshooter",
                vec!["--region".into(), format!("--save={}", out_str)],
            ),
        ];

        for (tool, args) in candidates {
            if let Some(bin) = Self::resolve_system_binary(tool) {
                tracing::info!(tool = *tool, "Running non-portal screenshot fallback");
                let output = Command::new(bin).args(args).output();
                if let Ok(out) = output {
                    let bytes = fs::read(&out_path).unwrap_or_default();
                    if out.status.success() && bytes.len() > 32 {
                        return Ok(bytes);
                    }
                    // If the tool ran cleanly or user dismissed selection without writing bytes -> Cancelled
                    return Err(AppError::CaptureCancelled);
                }
            }
        }

        Err(AppError::ScreenCaptureFailed(
            "Neither XDG Screenshot Portal nor a supported screenshot tool (slurp+grim, spectacle, gnome-screenshot, xfce4-screenshooter) is available".to_string(),
        ))
    }
}

impl Default for LinuxScreenCaptureProvider {
    fn default() -> Self {
        Self::new()
    }
}

enum PortalOutcome {
    Cancelled,
    PermissionDenied,
    Unavailable(String),
}

#[async_trait]
impl ScreenCaptureProvider for LinuxScreenCaptureProvider {
    async fn capture_interactive(&self) -> Result<Vec<u8>, AppError> {
        match Self::capture_via_portal().await {
            Ok(bytes) => {
                tracing::info!(
                    bytes = bytes.len(),
                    "XDG Portal interactive capture succeeded"
                );
                Ok(bytes)
            }
            // CRITICAL FIX (TS-005): NEVER fall back to gnome-screenshot when user cancels portal!
            Err(PortalOutcome::Cancelled) => Err(AppError::CaptureCancelled),
            Err(PortalOutcome::PermissionDenied) => Err(AppError::PermissionDenied(
                "Screenshot portal access was denied".to_string(),
            )),
            Err(PortalOutcome::Unavailable(reason)) => {
                tracing::info!(reason = %reason, "Portal unavailable, trying CLI screenshot fallback");
                tokio::task::spawn_blocking(Self::capture_via_cli_fallback)
                    .await
                    .map_err(|e| AppError::Internal(format!("CLI fallback task panicked: {}", e)))?
            }
        }
    }
}
