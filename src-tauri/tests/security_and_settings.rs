use textshot_lib::shared::config::{AppSettings, ConfigStore, CURRENT_SCHEMA_VERSION};
use textshot_lib::shared::utils::{private_runtime_dir, validate_language_spec};

#[test]
fn private_runtime_dir_has_owner_only_permissions() {
    let dir = private_runtime_dir().expect("private runtime dir");
    assert!(dir.is_dir());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&dir).expect("stat").permissions().mode() & 0o777;
        assert_eq!(mode, 0o700, "runtime dir must be 0700, got {:o}", mode);
    }
}

#[test]
fn rejects_injection_and_path_traversal_in_language_specs() {
    for bad in [
        "../etc/passwd",
        "--tessdata-dir=/tmp",
        "eng; cat /etc/shadow",
        "eng$(whoami)",
        "eng|id",
        "",
        "   ",
    ] {
        assert!(
            validate_language_spec(bad).is_err(),
            "Expected '{}' to be rejected",
            bad
        );
    }
}

#[test]
fn settings_persistence_is_atomic_private_and_migrates_legacy() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let store = ConfigStore::new(tmp.path().to_path_buf());

    // Simulate legacy v0.1.3 config
    std::fs::write(
        store.settings_path(),
        r#"{"schema_version":1,"ocr_language":"eng+ara+fra+spa","auto_copy":false}"#,
    )
    .expect("write legacy");

    let loaded = store.load_settings();
    assert_eq!(loaded.schema_version, CURRENT_SCHEMA_VERSION);
    assert_eq!(loaded.ocr_language, "auto");
    assert!(!loaded.auto_copy);

    let updated = AppSettings {
        save_screenshot: true,
        history_enabled: true,
        ..loaded
    };
    store.save_settings(&updated).expect("save updated");

    let reloaded = store.load_settings();
    assert!(reloaded.save_screenshot);
    assert!(reloaded.history_enabled);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(store.settings_path())
            .expect("stat")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }
}
