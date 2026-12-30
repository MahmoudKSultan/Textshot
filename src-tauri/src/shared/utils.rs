use crate::shared::errors::AppError;
use chrono::Local;
use std::fs;
use std::path::{Path, PathBuf};

/// Local wall-clock HH:MM:SS timestamp for UI display (fixes UTC bug TS-028).
pub fn format_local_time() -> String {
    Local::now().format("%H:%M:%S").to_string()
}

/// ISO-8601 local timestamp for history records and saved screenshot filenames.
pub fn format_local_iso() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

/// Filename-safe local timestamp for saved screenshots.
pub fn format_filename_timestamp() -> String {
    Local::now().format("%Y%m%d_%H%M%S").to_string()
}

/// Validate Tesseract / BCP-47 language selector strings against strict allowlist.
/// Prevents path traversal, CLI flag injection, or malformed empty values.
pub fn validate_language_spec(spec: &str) -> Result<String, AppError> {
    let trimmed = spec.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return Err(AppError::InvalidInput(
            "Language specification must be 1..64 characters".to_string(),
        ));
    }
    if trimmed == "auto" {
        return Ok("auto".to_string());
    }
    let valid_chars = trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '_' | '-'));
    if !valid_chars
        || trimmed.starts_with('-')
        || trimmed.starts_with('+')
        || trimmed.ends_with('+')
        || trimmed.contains("..")
    {
        return Err(AppError::InvalidInput(format!(
            "Unsupported language specification '{}'",
            trimmed
        )));
    }
    Ok(trimmed.to_string())
}

/// Create or return a private, per-user runtime directory (mode 0700 on Unix)
/// stored in RAM-backed `$XDG_RUNTIME_DIR/textshot` when available so transient
/// screenshots never touch shared `/tmp` or persistent disk unnecessarily (TS-013).
pub fn private_runtime_dir() -> Result<PathBuf, AppError> {
    let base = dirs::runtime_dir()
        .or_else(dirs::cache_dir)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("textshot");
    fs::create_dir_all(&dir)
        .map_err(|e| AppError::StorageError(format!("Failed to create runtime dir: {}", e)))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))
            .map_err(|e| AppError::StorageError(format!("Failed to chmod runtime dir: {}", e)))?;
    }

    Ok(dir)
}

/// Atomically write bytes to a file (write to sibling temp file, chmod 0600 on Unix, rename).
pub fn atomic_write_private(path: &Path, content: &[u8]) -> Result<(), AppError> {
    let parent = path
        .parent()
        .ok_or_else(|| AppError::StorageError("Target path has no parent directory".to_string()))?;
    fs::create_dir_all(parent)
        .map_err(|e| AppError::StorageError(format!("Failed to create directory: {}", e)))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
    }

    let mut tmp = tempfile::Builder::new()
        .prefix(".textshot_tmp_")
        .tempfile_in(parent)
        .map_err(|e| AppError::StorageError(format!("Failed to create temp file: {}", e)))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        tmp.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| AppError::StorageError(format!("Failed to chmod temp file: {}", e)))?;
    }

    use std::io::Write;
    tmp.write_all(content)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|e| AppError::StorageError(format!("Failed to write file: {}", e)))?;

    tmp.persist(path)
        .map_err(|e| AppError::StorageError(format!("Failed to persist file: {}", e.error)))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_language_allowlist() {
        assert_eq!(validate_language_spec("auto").unwrap(), "auto");
        assert_eq!(validate_language_spec("eng").unwrap(), "eng");
        assert_eq!(validate_language_spec("eng+ara").unwrap(), "eng+ara");
        assert_eq!(
            validate_language_spec("chi_sim+eng").unwrap(),
            "chi_sim+eng"
        );
        assert!(validate_language_spec("").is_err());
        assert!(validate_language_spec("-l eng").is_err());
        assert!(validate_language_spec("../etc/passwd").is_err());
        assert!(validate_language_spec("eng;rm -rf /").is_err());
        assert!(validate_language_spec("+eng").is_err());
    }

    #[test]
    fn atomic_write_sets_private_permissions() {
        let dir = tempfile::tempdir().expect("tempdir");
        let target = dir.path().join("settings.json");
        atomic_write_private(&target, br#"{"ok":true}"#).expect("write");
        assert_eq!(fs::read_to_string(&target).unwrap(), r#"{"ok":true}"#);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&target).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
    }
}
