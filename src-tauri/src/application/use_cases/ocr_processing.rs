use crate::domain::models::ExtractionMode;

/// Strip invisible Unicode BiDi formatting control characters injected by Tesseract
/// in mixed Arabic/Latin lines (e.g. LRM U+200E, RLM U+200F, embeddings/isolates).
pub fn strip_bidi_controls(text: &str) -> String {
    text.chars()
        .filter(|&c| {
            !matches!(
                c,
                '\u{200E}'
                    | '\u{200F}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2066}'..='\u{2069}'
                    | '\u{FEFF}'
            )
        })
        .collect()
}

/// Remove common minimum leading spaces across all non-empty lines while preserving
/// relative indentation (essential for Python/Rust/YAML/JS code snippets — fixes TS-011).
fn dedent_preserving_indent(lines: &[&str]) -> Vec<String> {
    let min_indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.chars().take_while(|c| *c == ' ' || *c == '\t').count())
        .min()
        .unwrap_or(0);

    lines
        .iter()
        .map(|l| {
            if l.trim().is_empty() {
                String::new()
            } else {
                let trimmed_end = l.trim_end();
                let mut chars = trimmed_end.chars();
                for _ in 0..min_indent {
                    if matches!(chars.clone().next(), Some(' ' | '\t')) {
                        chars.next();
                    }
                }
                chars.as_str().to_string()
            }
        })
        .collect()
}

/// Heuristic: detect whether extracted lines look like indented code or structured blocks
/// so Auto mode does not destroy indentation even when the user didn't explicitly toggle Code mode.
pub fn looks_like_code_or_structured(lines: &[&str]) -> bool {
    let non_empty: Vec<&&str> = lines.iter().filter(|l| !l.trim().is_empty()).collect();
    if non_empty.len() < 2 {
        return false;
    }
    let indented_count = non_empty
        .iter()
        .filter(|l| l.starts_with("  ") || l.starts_with('\t'))
        .count();
    let code_token_hits = non_empty
        .iter()
        .filter(|l| {
            l.contains('{')
                || l.contains('}')
                || l.contains("->")
                || l.contains("=>")
                || l.contains("::")
                || l.contains("();")
                || l.trim_start().starts_with("$ ")
        })
        .count();
    indented_count >= 1 && (code_token_hits >= 1 || indented_count * 3 >= non_empty.len())
}

/// Normalize OCR text faithfully according to extraction mode.
/// NEVER performs hallucinated spell-correction or mutates symbols, URLs, credentials, or numbers.
pub fn normalize_text(raw: &str, mode: ExtractionMode, strip_bidi: bool) -> String {
    // Normalize CRLF / CR to LF first
    let normalized_nl = raw.replace("\r\n", "\n").replace('\r', "\n");
    let cleaned = if strip_bidi {
        strip_bidi_controls(&normalized_nl)
    } else {
        normalized_nl
    };

    let raw_lines: Vec<&str> = cleaned.lines().collect();

    // Trim leading/trailing completely blank lines
    let start = raw_lines.iter().position(|l| !l.trim().is_empty());
    let end = raw_lines.iter().rposition(|l| !l.trim().is_empty());
    let slice = match (start, end) {
        (Some(s), Some(e)) => &raw_lines[s..=e],
        _ => return String::new(),
    };

    match mode {
        ExtractionMode::Code => dedent_preserving_indent(slice).join("\n"),
        ExtractionMode::Table => {
            // Preserve internal spacing/tabs between columns while trimming trailing whitespace
            slice
                .iter()
                .map(|l| l.trim_end())
                .collect::<Vec<_>>()
                .join("\n")
        }
        ExtractionMode::SingleLine => {
            // Join soft line breaks with spaces while preserving paragraph breaks (blank lines)
            let mut paragraphs: Vec<String> = Vec::new();
            let mut current: Vec<String> = Vec::new();
            for line in slice {
                let t = line.trim();
                if t.is_empty() {
                    if !current.is_empty() {
                        paragraphs.push(current.join(" "));
                        current.clear();
                    }
                } else {
                    current.push(t.to_string());
                }
            }
            if !current.is_empty() {
                paragraphs.push(current.join(" "));
            }
            paragraphs.join("\n\n")
        }
        ExtractionMode::Prose => {
            // Preserve paragraph breaks, clean accidental leading/trailing noise spaces per line
            slice
                .iter()
                .map(|l| l.trim())
                .collect::<Vec<_>>()
                .join("\n")
        }
        ExtractionMode::Auto => {
            if looks_like_code_or_structured(slice) {
                dedent_preserving_indent(slice).join("\n")
            } else {
                // Keep trailing trim & preserve relative indent if lines have intentional multi-space columns
                let has_columns = slice.iter().any(|l| l.trim().contains("   "));
                if has_columns {
                    slice
                        .iter()
                        .map(|l| l.trim_end())
                        .collect::<Vec<_>>()
                        .join("\n")
                } else {
                    slice
                        .iter()
                        .map(|l| l.trim())
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            }
        }
    }
}

/// Merge newly captured text into existing clipboard text when Additive Mode is enabled.
pub fn merge_additive_text(existing: &str, new_text: &str) -> String {
    if existing.trim().is_empty() {
        new_text.to_string()
    } else {
        format!("{}\n{}", existing.trim_end_matches('\n'), new_text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_mode_preserves_relative_indentation() {
        let raw = "    fn main() {\n        let x = 42;\n        println!(\"{}\", x);\n    }\n";
        let out = normalize_text(raw, ExtractionMode::Code, true);
        assert_eq!(
            out,
            "fn main() {\n    let x = 42;\n    println!(\"{}\", x);\n}"
        );
    }

    #[test]
    fn auto_mode_preserves_code_indentation_without_explicit_toggle() {
        let raw = "pub fn test() -> bool {\n    let ok = true;\n    ok\n}";
        let out = normalize_text(raw, ExtractionMode::Auto, true);
        assert!(out.contains("\n    let ok = true;\n"));
    }

    #[test]
    fn strips_invisible_bidi_controls_without_mutating_arabic_or_urls() {
        let raw = "مشروع \u{200E}TextShot\u{200F} يدعم https://example.org/docs?a=1&b=2";
        let out = normalize_text(raw, ExtractionMode::Auto, true);
        assert_eq!(out, "مشروع TextShot يدعم https://example.org/docs?a=1&b=2");
        assert!(!out.contains('\u{200E}'));
        assert!(!out.contains('\u{200F}'));
    }

    #[test]
    fn single_line_mode_joins_wrapped_lines_and_keeps_paragraphs() {
        let raw = "Line one wrapped\nonto line two.\n\nSecond paragraph\nhere.";
        let out = normalize_text(raw, ExtractionMode::SingleLine, true);
        assert_eq!(
            out,
            "Line one wrapped onto line two.\n\nSecond paragraph here."
        );
    }

    #[test]
    fn table_mode_preserves_column_spacing() {
        let raw = "Engine      Latency   CER  \nTesseract   210 ms    1.8%  ";
        let out = normalize_text(raw, ExtractionMode::Table, true);
        assert_eq!(out, "Engine      Latency   CER\nTesseract   210 ms    1.8%");
    }

    #[test]
    fn empty_or_whitespace_returns_empty() {
        assert_eq!(
            normalize_text("   \n\t \n  ", ExtractionMode::Auto, true),
            ""
        );
    }

    #[test]
    fn additive_merge_appends_cleanly() {
        assert_eq!(merge_additive_text("", "first"), "first");
        assert_eq!(merge_additive_text("first\n", "second"), "first\nsecond");
    }
}
