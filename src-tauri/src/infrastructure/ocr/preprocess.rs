use crate::domain::models::ExtractionMode;
use crate::shared::errors::AppError;
use image::imageops::FilterType;
use image::{DynamicImage, GrayImage, Luma};

pub const MAX_IMAGE_BYTES: usize = 50 * 1024 * 1024; // 50 MB guard
pub const MAX_IMAGE_DIM: u32 = 16_384;
pub const TARGET_DPI: u32 = 300;
const PIXELS_PER_METER_300_DPI: u32 = 11_811; // 300 / 0.0254

#[derive(Debug, Clone)]
pub struct PreprocessedImage {
    pub png_bytes: Vec<u8>,
    pub orig_width: u32,
    pub orig_height: u32,
    pub final_width: u32,
    pub final_height: u32,
    pub was_dark_mode: bool,
    pub scale_factor: u32,
}

/// Safely decode image bytes with strict size and dimension guards against DoS/OOM.
pub fn decode_image_checked(bytes: &[u8]) -> Result<DynamicImage, AppError> {
    if bytes.is_empty() {
        return Err(AppError::InvalidInput("Empty image payload".to_string()));
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(AppError::InvalidInput(format!(
            "Image exceeds maximum allowed size ({} MB)",
            MAX_IMAGE_BYTES / (1024 * 1024)
        )));
    }
    let img = image::load_from_memory(bytes)
        .map_err(|e| AppError::InvalidInput(format!("Unsupported or invalid image: {}", e)))?;

    if img.width() == 0 || img.height() == 0 {
        return Err(AppError::InvalidInput(
            "Image has zero dimensions".to_string(),
        ));
    }
    if img.width() > MAX_IMAGE_DIM || img.height() > MAX_IMAGE_DIM {
        return Err(AppError::InvalidInput(format!(
            "Image dimensions {}x{} exceed maximum {}",
            img.width(),
            img.height(),
            MAX_IMAGE_DIM
        )));
    }
    Ok(img)
}

/// Compute median luminance (0..=255) using a 256-bin histogram in O(N).
pub fn median_luminance(gray: &GrayImage) -> u8 {
    let mut hist = [0u64; 256];
    let total = (gray.width() as u64) * (gray.height() as u64);
    if total == 0 {
        return 255;
    }
    for p in gray.pixels() {
        hist[p[0] as usize] += 1;
    }
    let half = total / 2;
    let mut acc = 0u64;
    for (idx, count) in hist.iter().enumerate() {
        acc += count;
        if acc >= half {
            return idx as u8;
        }
    }
    255
}

/// 1%-clipped linear autocontrast stretch — dramatically improves faint/low-contrast UI text
/// while keeping anti-aliased glyph edges smooth (avoiding Otsu's Arabic dot breakage).
pub fn autocontrast(gray: &GrayImage, cutoff_pct: f64) -> GrayImage {
    let mut hist = [0u64; 256];
    let total = (gray.width() as u64) * (gray.height() as u64);
    if total == 0 {
        return gray.clone();
    }
    for p in gray.pixels() {
        hist[p[0] as usize] += 1;
    }

    let cut = ((total as f64) * cutoff_pct / 100.0) as u64;
    let mut lo = 0u8;
    let mut acc = 0u64;
    for (i, &c) in hist.iter().enumerate() {
        acc += c;
        if acc > cut {
            lo = i as u8;
            break;
        }
    }

    let mut hi = 255u8;
    acc = 0;
    for (i, &c) in hist.iter().enumerate().rev() {
        acc += c;
        if acc > cut {
            hi = i as u8;
            break;
        }
    }

    if hi <= lo || (lo == 0 && hi == 255) {
        return gray.clone();
    }

    let span = (hi - lo) as f32;
    let mut lut = [0u8; 256];
    for (i, slot) in lut.iter_mut().enumerate() {
        let v = i as u8;
        if v <= lo {
            *slot = 0;
        } else if v >= hi {
            *slot = 255;
        } else {
            *slot = (((v - lo) as f32 * 255.0) / span).round().clamp(0.0, 255.0) as u8;
        }
    }

    let mut out = GrayImage::new(gray.width(), gray.height());
    for (x, y, p) in gray.enumerate_pixels() {
        out.put_pixel(x, y, Luma([lut[p[0] as usize]]));
    }
    out
}

/// Add a solid white quiet border around the image (improves Tesseract edge glyph recognition).
pub fn pad_white(gray: &GrayImage, border: u32) -> GrayImage {
    let new_w = gray.width().saturating_add(border * 2);
    let new_h = gray.height().saturating_add(border * 2);
    let mut out = GrayImage::from_pixel(new_w, new_h, Luma([255]));
    image::imageops::overlay(&mut out, gray, i64::from(border), i64::from(border));
    out
}

/// Encode an 8-bit grayscale image as PNG with an explicit 300 DPI `pHYs` chunk
/// so Tesseract never warns "Invalid resolution 0 dpi. Using 70 instead."
pub fn encode_grayscale_png_300dpi(gray: &GrayImage) -> Result<Vec<u8>, AppError> {
    let mut buf = Vec::with_capacity((gray.width() * gray.height() / 2).max(4096) as usize);
    {
        let mut encoder = png::Encoder::new(&mut buf, gray.width(), gray.height());
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.set_pixel_dims(Some(png::PixelDimensions {
            xppu: PIXELS_PER_METER_300_DPI,
            yppu: PIXELS_PER_METER_300_DPI,
            unit: png::Unit::Meter,
        }));
        let mut writer = encoder
            .write_header()
            .map_err(|e| AppError::OcrFailed(format!("PNG header encode error: {}", e)))?;
        writer
            .write_image_data(gray.as_raw())
            .map_err(|e| AppError::OcrFailed(format!("PNG data encode error: {}", e)))?;
    }
    Ok(buf)
}

/// Full OCR preprocessing pipeline backed by empirical TextShot benchmark findings:
/// 1. Convert to luminance grayscale
/// 2. Detect dark-mode screenshots (median luminance < 120) and auto-invert
/// 3. Apply 1%-clipped autocontrast to lift low-contrast UI/muted captions
/// 4. Adaptive Lanczos3 upscale (3x for tiny/short crops, 2x for standard regions, 1x for huge crops)
/// 5. Gentle unsharp mask (softer for Arabic/mixed to preserve thin cursive dots)
/// 6. Add 24px white padding + explicit 300 DPI PNG metadata
pub fn preprocess_for_ocr(
    img: &DynamicImage,
    mode: ExtractionMode,
    contains_arabic: bool,
) -> Result<PreprocessedImage, AppError> {
    let orig_width = img.width();
    let orig_height = img.height();

    let mut gray = img.to_luma8();
    let median = median_luminance(&gray);
    let was_dark_mode = median < 120;
    if was_dark_mode {
        for p in gray.pixels_mut() {
            p[0] = 255 - p[0];
        }
    }

    gray = autocontrast(&gray, 1.0);

    // Choose adaptive upscale factor (bounded so massive full-4K screenshots stay fast)
    let scale_factor: u32 = if orig_height < 130 && orig_width < 1200 {
        3
    } else if orig_width < 1800 && orig_height < 1400 {
        2
    } else {
        1
    };

    let scaled = if scale_factor > 1 {
        image::imageops::resize(
            &gray,
            orig_width * scale_factor,
            orig_height * scale_factor,
            FilterType::Lanczos3,
        )
    } else {
        gray
    };

    // Gentle sharpening helps blurry/small Latin/code while staying soft for Arabic ligatures
    let sharpened = if contains_arabic {
        scaled
    } else {
        let (sigma, threshold) = match mode {
            ExtractionMode::Code | ExtractionMode::Table => (0.9, 4),
            _ => (1.0, 3),
        };
        image::imageops::unsharpen(&scaled, sigma, threshold)
    };

    let padded = pad_white(&sharpened, 24);
    let final_width = padded.width();
    let final_height = padded.height();
    let png_bytes = encode_grayscale_png_300dpi(&padded)?;

    Ok(PreprocessedImage {
        png_bytes,
        orig_width,
        orig_height,
        final_width,
        final_height,
        was_dark_mode,
        scale_factor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_mode_image_is_auto_inverted() {
        let dark = DynamicImage::ImageLuma8(GrayImage::from_pixel(200, 80, Luma([24])));
        let out = preprocess_for_ocr(&dark, ExtractionMode::Auto, false).expect("preprocess");
        assert!(out.was_dark_mode);
        assert_eq!(out.scale_factor, 3);
        assert_eq!(out.final_width, 200 * 3 + 48);
        assert_eq!(out.final_height, 80 * 3 + 48);
    }

    #[test]
    fn light_mode_image_is_not_inverted() {
        let light = DynamicImage::ImageLuma8(GrayImage::from_pixel(800, 300, Luma([245])));
        let out = preprocess_for_ocr(&light, ExtractionMode::Auto, false).expect("preprocess");
        assert!(!out.was_dark_mode);
        assert_eq!(out.scale_factor, 2);
    }

    #[test]
    fn autocontrast_expands_low_contrast_range() {
        let mut g = GrayImage::from_pixel(100, 100, Luma([220]));
        for x in 10..40 {
            for y in 10..40 {
                g.put_pixel(x, y, Luma([150]));
            }
        }
        let stretched = autocontrast(&g, 1.0);
        assert_eq!(stretched.get_pixel(20, 20)[0], 0);
        assert_eq!(stretched.get_pixel(90, 90)[0], 255);
    }

    #[test]
    fn png_contains_300dpi_phys_chunk() {
        let g = GrayImage::from_pixel(64, 32, Luma([200]));
        let bytes = encode_grayscale_png_300dpi(&g).expect("encode");
        let decoder = png::Decoder::new(bytes.as_slice());
        let reader = decoder.read_info().expect("read png info");
        let phys = reader.info().pixel_dims.expect("pHYs chunk present");
        assert_eq!(phys.xppu, PIXELS_PER_METER_300_DPI);
        assert_eq!(phys.yppu, PIXELS_PER_METER_300_DPI);
    }

    #[test]
    fn rejects_empty_and_corrupt_image_bytes() {
        assert!(decode_image_checked(&[]).is_err());
        assert!(decode_image_checked(b"not a png").is_err());
    }
}
