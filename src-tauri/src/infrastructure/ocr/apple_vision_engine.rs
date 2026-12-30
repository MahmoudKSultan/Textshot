#![cfg(target_os = "macos")]

use crate::application::interfaces::ocr_provider::OcrEngine;
use crate::application::use_cases::ocr_processing::normalize_text;
use crate::domain::models::{LanguageInfo, OcrOptions, OcrResult};
use crate::shared::errors::AppError;
use image::DynamicImage;
use objc2::rc::Retained;
use objc2::ClassType;
use objc2_foundation::{NSArray, NSData, NSDictionary, NSString};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel,
};
use std::io::Cursor;
use std::time::Instant;

pub struct AppleVisionEngine;

impl AppleVisionEngine {
    pub fn new() -> Self {
        Self
    }

    fn map_langs(spec: &str) -> Vec<&'static str> {
        if spec == "auto" {
            return vec!["en-US", "ar-SA", "fr-FR", "es-ES"];
        }
        spec.split('+')
            .map(|p| match p {
                "ara" | "ar" => "ar-SA",
                "fra" | "fr" => "fr-FR",
                "spa" | "es" => "es-ES",
                "deu" | "de" => "de-DE",
                _ => "en-US",
            })
            .collect()
    }
}

impl Default for AppleVisionEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl OcrEngine for AppleVisionEngine {
    fn id(&self) -> &'static str {
        "apple_vision"
    }

    fn recognize(&self, image: &DynamicImage, options: &OcrOptions) -> Result<OcrResult, AppError> {
        let t_pre = Instant::now();
        let mut png_buf = Cursor::new(Vec::new());
        image
            .write_to(&mut png_buf, image::ImageFormat::Png)
            .map_err(|e| AppError::OcrFailed(format!("PNG encode error: {}", e)))?;
        let png_bytes = png_buf.into_inner();
        let preprocess_ms = t_pre.elapsed().as_millis() as u64;

        let t_rec = Instant::now();
        let (raw_text, confidence) = unsafe {
            let ns_data = NSData::with_bytes(&png_bytes);
            let empty_opts = NSDictionary::new();
            let handler = VNImageRequestHandler::initWithData_options(
                VNImageRequestHandler::alloc(),
                &ns_data,
                &empty_opts,
            );

            let request = VNRecognizeTextRequest::new();
            request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
            // Disable automatic language correction so code/URLs/credentials are never hallucinated!
            request.setUsesLanguageCorrection(false);

            let lang_strings: Vec<Retained<NSString>> = Self::map_langs(&options.language)
                .into_iter()
                .map(NSString::from_str)
                .collect();
            let lang_array = NSArray::from_id_slice(&lang_strings);
            request.setRecognitionLanguages(&lang_array);

            let req_as_base: Retained<VNRequest> =
                Retained::into_super(Retained::into_super(request.clone()));
            let requests = NSArray::from_id_slice(&[req_as_base]);

            handler
                .performRequests_error(&requests)
                .map_err(|e| AppError::OcrFailed(format!("Apple Vision failed: {:?}", e)))?;

            let mut lines: Vec<String> = Vec::new();
            let mut conf_sum = 0.0f64;
            let mut conf_count = 0usize;

            if let Some(results) = request.results() {
                let count = results.count();
                for idx in 0..count {
                    let obs = results.objectAtIndex(idx);
                    let candidates = obs.topCandidates(1);
                    if let Some(best) = candidates.firstObject() {
                        lines.push(best.string().to_string());
                        conf_sum += f64::from(best.confidence()) * 100.0;
                        conf_count += 1;
                    }
                }
            }

            let avg_conf = if conf_count > 0 {
                conf_sum / (conf_count as f64)
            } else {
                0.0
            };
            (lines.join("\n"), avg_conf)
        };

        let recognize_ms = t_rec.elapsed().as_millis() as u64;
        let text = normalize_text(&raw_text, options.mode, options.strip_bidi_controls);

        Ok(OcrResult {
            text,
            raw_text,
            confidence,
            language_used: options.language.clone(),
            engine_id: self.id().to_string(),
            preprocess_ms,
            recognize_ms,
        })
    }

    fn available_languages(&self) -> Vec<LanguageInfo> {
        vec![
            LanguageInfo {
                code: "eng".into(),
                name: "English".into(),
                native_name: "English".into(),
                installed: true,
                is_best_model: true,
                rtl: false,
            },
            LanguageInfo {
                code: "ara".into(),
                name: "Arabic".into(),
                native_name: "العربية".into(),
                installed: true,
                is_best_model: true,
                rtl: true,
            },
            LanguageInfo {
                code: "fra".into(),
                name: "French".into(),
                native_name: "Français".into(),
                installed: true,
                is_best_model: true,
                rtl: false,
            },
            LanguageInfo {
                code: "spa".into(),
                name: "Spanish".into(),
                native_name: "Español".into(),
                installed: true,
                is_best_model: true,
                rtl: false,
            },
            LanguageInfo {
                code: "deu".into(),
                name: "German".into(),
                native_name: "Deutsch".into(),
                installed: true,
                is_best_model: true,
                rtl: false,
            },
        ]
    }

    fn is_available(&self) -> bool {
        true
    }
}
