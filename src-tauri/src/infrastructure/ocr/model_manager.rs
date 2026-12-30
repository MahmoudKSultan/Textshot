use crate::domain::models::{LanguageInfo, ModelCatalogEntry};
use crate::shared::errors::AppError;
use crate::shared::utils::atomic_write_private;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Pinned immutable v4.1.0 `tessdata_best` catalog with verified SHA-256 digests.
/// Downloads are 100% optional, explicit user-initiated actions only.
struct CatalogSpec {
    code: &'static str,
    name: &'static str,
    native_name: &'static str,
    rtl: bool,
    size_mb: u32,
    sha256: &'static str,
}

const CATALOG: &[CatalogSpec] = &[
    CatalogSpec {
        code: "eng",
        name: "English",
        native_name: "English",
        rtl: false,
        size_mb: 15,
        sha256: "8280aed0782fe27257a68ea10fe7ef324ca0f8d85bd2fd145d1c2b560bcb66ba",
    },
    CatalogSpec {
        code: "ara",
        name: "Arabic",
        native_name: "العربية",
        rtl: true,
        size_mb: 13,
        sha256: "ab9d157d8e38ca00e7e39c7d5363a5239e053f5b0dbdb3167dde9d8124335896",
    },
    CatalogSpec {
        code: "fra",
        name: "French",
        native_name: "Français",
        rtl: false,
        size_mb: 14,
        sha256: "907743d98915c91a3906dfbf6e48b97598346698fe53aaa797e1a064ffcac913",
    },
    CatalogSpec {
        code: "spa",
        name: "Spanish",
        native_name: "Español",
        rtl: false,
        size_mb: 15,
        sha256: "e2c1ffdad8b30f26c45d4017a9183d3a7f9aa69e59918be4f88b126fac99ab2c",
    },
    CatalogSpec {
        code: "deu",
        name: "German",
        native_name: "Deutsch",
        rtl: false,
        size_mb: 15,
        sha256: "8407331d6aa0229dc927685c01a7938fc5a641d1a9524f74838cdac599f0d06e",
    },
];

const TESSDATA_BEST_BASE_URL: &str =
    "https://raw.githubusercontent.com/tesseract-ocr/tessdata_best/4.1.0";

pub fn user_tessdata_dir() -> PathBuf {
    dirs::data_local_dir()
        .or_else(dirs::config_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("textshot")
        .join("tessdata")
}

fn system_tessdata_dirs() -> Vec<PathBuf> {
    let mut dirs_list = Vec::new();
    if let Ok(env_prefix) = std::env::var("TESSDATA_PREFIX") {
        dirs_list.push(PathBuf::from(env_prefix));
    }
    for candidate in [
        "/usr/share/tesseract-ocr/5/tessdata",
        "/usr/share/tesseract-ocr/4.00/tessdata",
        "/usr/share/tessdata",
        "/usr/local/share/tessdata",
        "/opt/homebrew/share/tessdata",
    ] {
        let p = PathBuf::from(candidate);
        if p.is_dir() {
            dirs_list.push(p);
        }
    }
    dirs_list
}

fn scan_dir_codes(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if let Some(code) = name.strip_suffix(".traineddata") {
                    if code != "osd" && code != "equ" {
                        out.push(code.to_string());
                    }
                }
            }
        }
    }
    out
}

pub fn discover_installed_languages(custom_dir: Option<&Path>) -> Vec<LanguageInfo> {
    let best_dir = custom_dir
        .map(PathBuf::from)
        .unwrap_or_else(user_tessdata_dir);
    let best_codes = scan_dir_codes(&best_dir);

    let mut sys_codes = Vec::new();
    for dir in system_tessdata_dirs() {
        sys_codes.extend(scan_dir_codes(&dir));
    }

    let mut map: BTreeMap<String, LanguageInfo> = BTreeMap::new();

    for spec in CATALOG {
        let has_best = best_codes.iter().any(|c| c == spec.code);
        let has_sys = sys_codes.iter().any(|c| c == spec.code);
        map.insert(
            spec.code.to_string(),
            LanguageInfo {
                code: spec.code.to_string(),
                name: spec.name.to_string(),
                native_name: spec.native_name.to_string(),
                installed: has_best || has_sys,
                is_best_model: has_best,
                rtl: spec.rtl,
            },
        );
    }

    // Include any additional system-installed Tesseract language packs
    for code in sys_codes.into_iter().chain(best_codes.clone()) {
        map.entry(code.clone()).or_insert_with(|| {
            let has_best = best_codes.iter().any(|c| c == &code);
            LanguageInfo {
                code: code.clone(),
                name: code.to_uppercase(),
                native_name: code.clone(),
                installed: true,
                is_best_model: has_best,
                rtl: matches!(code.as_str(), "ara" | "heb" | "fas" | "urd"),
            }
        });
    }

    map.into_values().collect()
}

pub fn list_model_catalog(custom_dir: Option<&Path>) -> Vec<ModelCatalogEntry> {
    let dir = custom_dir
        .map(PathBuf::from)
        .unwrap_or_else(user_tessdata_dir);
    CATALOG
        .iter()
        .map(|spec| {
            let target = dir.join(format!("{}.traineddata", spec.code));
            ModelCatalogEntry {
                code: spec.code.to_string(),
                name: format!("{} (tessdata_best)", spec.name),
                size_mb: spec.size_mb,
                sha256: spec.sha256.to_string(),
                url: format!("{}/{}.traineddata", TESSDATA_BEST_BASE_URL, spec.code),
                installed: target.is_file(),
            }
        })
        .collect()
}

pub fn verify_sha256(bytes: &[u8], expected_hex: &str) -> Result<(), AppError> {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let actual = hex::encode(hasher.finalize());
    if actual.eq_ignore_ascii_case(expected_hex) {
        Ok(())
    } else {
        Err(AppError::ChecksumMismatch(format!(
            "expected {}, got {}",
            expected_hex, actual
        )))
    }
}

/// Explicitly download an optional `tessdata_best` model over HTTPS, verify its SHA-256 digest,
/// and atomically store it inside the user's private tessdata folder.
pub fn download_best_model(code: &str, custom_dir: Option<&Path>) -> Result<PathBuf, AppError> {
    let spec = CATALOG
        .iter()
        .find(|s| s.code == code)
        .ok_or_else(|| AppError::InvalidInput(format!("Unknown model '{}'", code)))?;

    let url = format!("{}/{}.traineddata", TESSDATA_BEST_BASE_URL, spec.code);
    tracing::info!(
        model = spec.code,
        "Downloading verified tessdata_best model"
    );

    let resp = ureq::get(&url)
        .call()
        .map_err(|e| AppError::NetworkError(format!("HTTPS request failed: {}", e)))?;

    // Hard cap at 64 MB to protect disk/memory
    let mut bytes = Vec::with_capacity((spec.size_mb as usize) * 1024 * 1024);
    resp.into_reader()
        .take(64 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| AppError::NetworkError(format!("Failed reading response body: {}", e)))?;

    verify_sha256(&bytes, spec.sha256)?;

    let dir = custom_dir
        .map(PathBuf::from)
        .unwrap_or_else(user_tessdata_dir);
    let target = dir.join(format!("{}.traineddata", spec.code));
    atomic_write_private(&target, &bytes)?;

    tracing::info!(
        model = spec.code,
        bytes = bytes.len(),
        "Installed verified tessdata_best model"
    );
    Ok(target)
}

pub fn delete_best_model(code: &str, custom_dir: Option<&Path>) -> Result<(), AppError> {
    if !CATALOG.iter().any(|s| s.code == code) {
        return Err(AppError::InvalidInput(format!("Unknown model '{}'", code)));
    }
    let dir = custom_dir
        .map(PathBuf::from)
        .unwrap_or_else(user_tessdata_dir);
    let target = dir.join(format!("{}.traineddata", code));
    if target.exists() {
        fs::remove_file(&target)
            .map_err(|e| AppError::StorageError(format!("Failed removing model: {}", e)))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_verification_detects_tampering() {
        let payload = b"textshot-test-model";
        let mut h = Sha256::new();
        h.update(payload);
        let good = hex::encode(h.finalize());
        assert!(verify_sha256(payload, &good).is_ok());
        assert!(verify_sha256(b"tampered", &good).is_err());
    }

    #[test]
    fn catalog_contains_eng_and_ara() {
        let list = list_model_catalog(None);
        assert!(list.iter().any(|m| m.code == "eng"));
        assert!(list.iter().any(|m| m.code == "ara"));
    }
}
