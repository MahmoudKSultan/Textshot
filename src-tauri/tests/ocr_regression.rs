#![cfg(any(target_os = "linux", feature = "ocr-tesseract"))]

use serde::Deserialize;
use std::path::PathBuf;
use textshot_lib::application::interfaces::ocr_provider::OcrEngine;
use textshot_lib::domain::models::{ExtractionMode, OcrOptions};
use textshot_lib::infrastructure::ocr::preprocess::decode_image_checked;
use textshot_lib::infrastructure::ocr::tesseract_engine::TesseractEngine;

#[derive(Debug, Deserialize)]
struct Fixture {
    id: String,
    file: String,
    lang_group: String,
    mode: String,
    ground_truth: String,
}

fn levenshtein<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    let (n, m) = (a.len(), b.len());
    if n == 0 {
        return m;
    }
    if m == 0 {
        return n;
    }
    let mut prev: Vec<usize> = (0..=m).collect();
    let mut curr = vec![0usize; m + 1];
    for i in 1..=n {
        curr[0] = i;
        for j in 1..=m {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[m]
}

fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn cer_raw(gt: &str, pred: &str) -> f64 {
    let a: Vec<char> = gt.trim().chars().collect();
    let b: Vec<char> = pred.trim().chars().collect();
    levenshtein(&a, &b) as f64 / a.len().max(1) as f64
}

fn cer_ws(gt: &str, pred: &str) -> f64 {
    let a: Vec<char> = normalize_ws(gt).chars().collect();
    let b: Vec<char> = normalize_ws(pred).chars().collect();
    levenshtein(&a, &b) as f64 / a.len().max(1) as f64
}

fn parse_mode(m: &str) -> ExtractionMode {
    match m {
        "code" => ExtractionMode::Code,
        "table" => ExtractionMode::Table,
        "prose" => ExtractionMode::Prose,
        "single_line" => ExtractionMode::SingleLine,
        _ => ExtractionMode::Auto,
    }
}

fn benchmark_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("ocr-benchmark")
}

#[test]
fn real_production_ocr_regression_english_arabic_code_and_indentation() {
    let dir = benchmark_dir();
    let manifest_path = dir.join("manifest_v2.json");
    if !manifest_path.is_file() {
        panic!("Missing expanded benchmark manifest at {:?}", manifest_path);
    }

    let fixtures: Vec<Fixture> =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path).expect("read manifest"))
            .expect("parse manifest");

    let custom_dir = std::env::var("TESSDATA_BEST_DIR").ok().map(PathBuf::from);
    let engine = TesseractEngine::new(custom_dir);
    assert!(
        engine.is_available(),
        "Tesseract must be available for regression tests"
    );

    let mut en_ws_cers = Vec::new();
    let mut en_raw_cers = Vec::new();
    let mut ar_pure_ws_cers = Vec::new();
    let mut ar_mixed_ws_cers = Vec::new();

    for f in &fixtures {
        let img_bytes = std::fs::read(dir.join(&f.file)).expect("read fixture png");
        let img = decode_image_checked(&img_bytes).expect("decode fixture png");

        // Evaluate TRUE AUTOMATIC LANGUAGE SELECTION (no ground-truth expected_lang passed!)
        let opts = OcrOptions {
            language: "auto".to_string(),
            mode: parse_mode(&f.mode),
            strip_bidi_controls: true,
            engine_preference: "tesseract".to_string(),
        };

        let res = engine.recognize(&img, &opts).expect("recognize fixture");

        // Security/formatting regression: NEVER leave invisible BiDi markers when strip_bidi_controls = true
        assert!(
            !res.text.contains('\u{200E}') && !res.text.contains('\u{200F}'),
            "Invisible BiDi marker leaked in {}: {:?}",
            f.id,
            res.text
        );

        let r_cer = cer_raw(&f.ground_truth, &res.text);
        let w_cer = cer_ws(&f.ground_truth, &res.text);

        match f.lang_group.as_str() {
            "english" => {
                en_ws_cers.push(w_cer);
                en_raw_cers.push(r_cer);
            }
            "arabic_pure" => ar_pure_ws_cers.push(w_cer),
            "arabic_mixed" => ar_mixed_ws_cers.push(w_cer),
            _ => {}
        }

        // Strict indentation preservation check on held-out Python & Rust code fixtures (TS-011)
        if f.id == "04_programming_code_light" {
            assert!(
                res.text
                    .lines()
                    .any(|l| l.starts_with("    ") || l.starts_with("  ")),
                "Indentation lost in Rust code fixture:\n{}",
                res.text
            );
        }
        if f.id == "27_heldout_python_indent" {
            assert!(
                res.text.lines().any(|l| l.starts_with("    ")),
                "Indentation lost in Python code fixture:\n{}",
                res.text
            );
        }

        // Table accuracy check (baseline was 76.78% CER!)
        if f.id == "09_table_structured" {
            assert!(
                w_cer < 0.05,
                "Table CER regressed to {:.2}% (expected < 5%):\n{}",
                w_cer * 100.0,
                res.text
            );
        }
    }

    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let en_ws = mean(&en_ws_cers);
    let en_raw = mean(&en_raw_cers);
    let ar_pure = mean(&ar_pure_ws_cers);
    let ar_mixed = mean(&ar_mixed_ws_cers);

    println!(
        "PRODUCTION RUST OCR AUTO-LANG SUMMARY -> English WS CER: {:.2}% (Raw: {:.2}%), Pure Arabic WS CER: {:.2}%, Mixed BiDi WS CER: {:.2}%",
        en_ws * 100.0,
        en_raw * 100.0,
        ar_pure * 100.0,
        ar_mixed * 100.0,
    );

    assert!(
        en_ws < 0.03,
        "English auto-lang mean WS CER {:.2}% exceeded 3.0%",
        en_ws * 100.0
    );
    assert!(
        ar_pure < 0.08,
        "Pure Arabic auto-lang mean WS CER {:.2}% exceeded 8.0%",
        ar_pure * 100.0
    );
    assert!(
        ar_mixed < 0.20,
        "Mixed Arabic/English BiDi WS CER {:.2}% exceeded 20.0%",
        ar_mixed * 100.0
    );

    // Blank image must return empty text cleanly (not panic or hallucinate)
    let blank =
        image::DynamicImage::ImageLuma8(image::GrayImage::from_pixel(300, 120, image::Luma([255])));
    let blank_res = engine
        .recognize(&blank, &OcrOptions::default())
        .expect("blank image should not crash");
    assert!(
        blank_res.text.trim().is_empty(),
        "Blank image produced unexpected text: {:?}",
        blank_res.text
    );
}
