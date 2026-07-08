//! Utility functions for image processing.

use crate::constants::{LuminanceType, MAXRGB, SSOCR_BLACK};
use image::{Rgba, RgbaImage};

/// Clips an integer value to a given minimum and maximum bound.
#[inline(always)]
pub(crate) fn clip(val: i32, min_val: i32, max_val: i32) -> i32 {
    if val < min_val {
        min_val
    } else if val > max_val {
        max_val
    } else {
        val
    }
}

/// Calculates the luminance of a pixel based on the specified [`LuminanceType`].
#[inline(always)]
pub(crate) fn get_lum(color: &Rgba<u8>, lt: LuminanceType) -> f64 {
    let r = color[0] as f64;
    let g = color[1] as f64;
    let b = color[2] as f64;
    match lt {
        LuminanceType::Rec709 => 0.2125 * r + 0.7154 * g + 0.0721 * b,
        LuminanceType::Rec601 => 0.299 * r + 0.587 * g + 0.114 * b,
        LuminanceType::Linear => (r + g + b) * 0.3333333333333333,
        LuminanceType::Minimum => r.min(g).min(b),
        LuminanceType::Maximum => r.max(g).max(b),
        LuminanceType::Red => r,
        LuminanceType::Green => g,
        LuminanceType::Blue => b,
    }
}

/// Determines if a pixel's luminance value is considered set/active under a given threshold and foreground color.
#[inline(always)]
pub(crate) fn is_pixel_set(value: f64, threshold: f64, foreground: u8) -> bool {
    let limit = threshold / 100.0 * MAXRGB;
    if foreground == SSOCR_BLACK {
        value < limit
    } else {
        value >= limit
    }
}

/// Computes the threshold value (in percent) within a subregion of the image.
pub(crate) fn get_threshold(
    img: &RgbaImage,
    fraction: f64,
    lt: LuminanceType,
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
) -> f64 {
    let width = img.width() as i32;
    let height = img.height() as i32;

    if w == -1 {
        w = width;
    }
    if h == -1 {
        h = height;
    }

    if x + w > width {
        x = width - w;
    }
    if y + h > height {
        y = height - h;
    }
    if x < 0 {
        x = 0;
    }
    if y < 0 {
        y = 0;
    }

    let mut minval = MAXRGB;
    let mut maxval = 0.0;

    for xi in 0..w {
        let px = x + xi;
        if px < 0 || px >= width {
            continue;
        }
        for yi in 0..h {
            let py = y + yi;
            if py < 0 || py >= height {
                continue;
            }
            let color = img.get_pixel(px as u32, py as u32);
            let lum = get_lum(color, lt);
            if lum < minval {
                minval = lum;
            }
            if lum > maxval {
                maxval = lum;
            }
        }
    }

    (minval + fraction * (maxval - minval)) * 100.0 / MAXRGB
}

/// Finds an optimal threshold using iterative clustering (similar to Otsu's method).
pub(crate) fn iterative_threshold(img: &RgbaImage, thresh: f64, lt: LuminanceType) -> f64 {
    let mut new_thresh = thresh / 100.0;
    let width = img.width();
    let height = img.height();
    const EPSILON: f64 = 0.0000001;

    loop {
        let thresh_lum = MAXRGB * new_thresh;
        let old_thresh = new_thresh;
        let mut size_black = 0u64;
        let mut sum_black = 0u64;
        let mut size_white = 0u64;
        let mut sum_white = 0u64;

        for xi in 0..width {
            for yi in 0..height {
                let color = img.get_pixel(xi, yi);
                let lum = get_lum(color, lt).round() as u64;
                if (lum as f64) <= thresh_lum {
                    size_black += 1;
                    sum_black += lum;
                } else {
                    size_white += 1;
                    sum_white += lum;
                }
            }
        }

        if size_white == 0 || size_black == 0 {
            // Return original threshold on error
            return thresh;
        }

        let avg_white = sum_white as f64 / size_white as f64;
        let avg_black = sum_black as f64 / size_black as f64;
        new_thresh = (avg_white + avg_black) / (2.0 * MAXRGB);

        if (new_thresh - old_thresh).abs() <= EPSILON {
            break;
        }
    }

    new_thresh * 100.0
}
