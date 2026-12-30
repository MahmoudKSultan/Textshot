#[cfg(any(target_os = "linux", feature = "ocr-tesseract"))]
fn main() {
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use textshot_lib::application::interfaces::ocr_provider::OcrEngine;
    use textshot_lib::domain::models::{ExtractionMode, OcrOptions};
    use textshot_lib::infrastructure::ocr::preprocess::decode_image_checked;
    use textshot_lib::infrastructure::ocr::tesseract_engine::TesseractEngine;

    #[derive(Debug, Deserialize)]
    struct Fixture {
        id: String,
        file: String,
        category: String,
        lang_group: String,
        expected_lang: String,
        mode: String,
        held_out: bool,
        ground_truth: String,
    }

    #[derive(Debug, Serialize)]
    struct SampleMetric {
        id: String,
        category: String,
        lang_group: String,
        held_out: bool,
        lang_requested: String,
        lang_used: String,
        cer_raw: f64,
        wer_raw: f64,
        cer_ws: f64,
        wer_ws: f64,
        exact_raw: bool,
        exact_ws: bool,
        preprocess_ms: u64,
        recognize_ms: u64,
        total_ms: u64,
        confidence: f64,
    }

    fn lev<T: PartialEq>(a: &[T], b: &[T]) -> usize {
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

    fn norm_ws(s: &str) -> String {
        s.split_whitespace().collect::<Vec<_>>().join(" ")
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

    let bench_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("ocr-benchmark");
    let fixtures: Vec<Fixture> = serde_json::from_str(
        &std::fs::read_to_string(bench_dir.join("manifest_v2.json")).expect("read manifest_v2"),
    )
    .expect("parse manifest_v2");

    let custom_dir = std::env::var("TESSDATA_BEST_DIR").ok().map(PathBuf::from);
    let label = std::env::var("BENCH_LABEL").unwrap_or_else(|_| "production_rust".to_string());
    let mode_arg = std::env::var("BENCH_LANG_MODE").unwrap_or_else(|_| "auto".to_string());

    let engine = TesseractEngine::new(custom_dir);

    let mut results = Vec::new();
    for f in &fixtures {
        let bytes = std::fs::read(bench_dir.join(&f.file)).expect("read png");
        let img = decode_image_checked(&bytes).expect("decode png");
        let lang_req = if mode_arg == "targeted" {
            f.expected_lang.clone()
        } else {
            "auto".to_string()
        };
        let opts = OcrOptions {
            language: lang_req.clone(),
            mode: parse_mode(&f.mode),
            strip_bidi_controls: true,
            engine_preference: "tesseract".to_string(),
        };
        let r = engine.recognize(&img, &opts).expect("recognize");

        let gt_raw = f.ground_truth.trim();
        let pr_raw = r.text.trim();
        let gt_raw_c: Vec<char> = gt_raw.chars().collect();
        let pr_raw_c: Vec<char> = pr_raw.chars().collect();
        let cer_raw = lev(&gt_raw_c, &pr_raw_c) as f64 / gt_raw_c.len().max(1) as f64;

        let gt_raw_w: Vec<&str> = gt_raw.split_whitespace().collect();
        let pr_raw_w: Vec<&str> = pr_raw.split_whitespace().collect();
        let wer_raw = lev(&gt_raw_w, &pr_raw_w) as f64 / gt_raw_w.len().max(1) as f64;

        let gt_ws = norm_ws(gt_raw);
        let pr_ws = norm_ws(pr_raw);
        let gt_ws_c: Vec<char> = gt_ws.chars().collect();
        let pr_ws_c: Vec<char> = pr_ws.chars().collect();
        let cer_ws = lev(&gt_ws_c, &pr_ws_c) as f64 / gt_ws_c.len().max(1) as f64;

        let gt_ws_w: Vec<&str> = gt_ws.split(' ').collect();
        let pr_ws_w: Vec<&str> = pr_ws.split(' ').collect();
        let wer_ws = lev(&gt_ws_w, &pr_ws_w) as f64 / gt_ws_w.len().max(1) as f64;

        results.push(SampleMetric {
            id: f.id.clone(),
            category: f.category.clone(),
            lang_group: f.lang_group.clone(),
            held_out: f.held_out,
            lang_requested: lang_req,
            lang_used: r.language_used,
            cer_raw: (cer_raw * 10000.0).round() / 10000.0,
            wer_raw: (wer_raw * 10000.0).round() / 10000.0,
            cer_ws: (cer_ws * 10000.0).round() / 10000.0,
            wer_ws: (wer_ws * 10000.0).round() / 10000.0,
            exact_raw: gt_raw == pr_raw,
            exact_ws: gt_ws == pr_ws,
            preprocess_ms: r.preprocess_ms,
            recognize_ms: r.recognize_ms,
            total_ms: r.preprocess_ms + r.recognize_ms,
            confidence: r.confidence,
        });
    }

    let mut groups: BTreeMap<String, Vec<&SampleMetric>> = BTreeMap::new();
    for m in &results {
        groups.entry(m.lang_group.clone()).or_default().push(m);
    }

    println!("=== {} (lang_mode={}) ===", label, mode_arg);
    println!(
        "{:<16} | {:>3} | {:>8} | {:>8} | {:>8} | {:>8} | {:>8} | {:>8}",
        "Language Group", "N", "Raw CER", "WS CER", "Raw WER", "WS WER", "Pre(ms)", "Rec(ms)"
    );
    println!("{}", "-".repeat(86));
    for (g, list) in &groups {
        let n = list.len() as f64;
        let rc = list.iter().map(|m| m.cer_raw).sum::<f64>() / n * 100.0;
        let wc = list.iter().map(|m| m.cer_ws).sum::<f64>() / n * 100.0;
        let rw = list.iter().map(|m| m.wer_raw).sum::<f64>() / n * 100.0;
        let ww = list.iter().map(|m| m.wer_ws).sum::<f64>() / n * 100.0;
        let pm = list.iter().map(|m| m.preprocess_ms as f64).sum::<f64>() / n;
        let rm = list.iter().map(|m| m.recognize_ms as f64).sum::<f64>() / n;
        println!(
            "{:<16} | {:>3} | {:>7.2}% | {:>7.2}% | {:>7.2}% | {:>7.2}% | {:>7.1} | {:>7.1}",
            g,
            list.len(),
            rc,
            wc,
            rw,
            ww,
            pm,
            rm
        );
    }

    let held: Vec<&SampleMetric> = results.iter().filter(|m| m.held_out).collect();
    if !held.is_empty() {
        let n = held.len() as f64;
        println!(
            "HELD-OUT (N={}) -> Raw CER: {:.2}%, WS CER: {:.2}%, Mean Total: {:.1} ms",
            held.len(),
            held.iter().map(|m| m.cer_raw).sum::<f64>() / n * 100.0,
            held.iter().map(|m| m.cer_ws).sum::<f64>() / n * 100.0,
            held.iter().map(|m| m.total_ms as f64).sum::<f64>() / n
        );
    }

    let out_file = bench_dir.join(format!("results_{}.json", label));
    std::fs::write(&out_file, serde_json::to_string_pretty(&results).unwrap()).expect("write json");
    println!("Saved detailed Rust production metrics to {:?}", out_file);
}

#[cfg(not(any(target_os = "linux", feature = "ocr-tesseract")))]
fn main() {
    println!("ocr_bench requires Linux or --features ocr-tesseract");
}
