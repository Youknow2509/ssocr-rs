//! OCR recognition logic and segment-scanning algorithms.

use crate::defines::{
    self, Config, DigitStruct, Direction, LuminanceType,
    DARK, FIND_DARK, FIND_LIGHT, HORIZ_DOWN, HORIZ_MID, HORIZ_UP,
    LIGHT, OMIT_DECIMAL, UNKNOWN, VERT_LEFT_DOWN, VERT_LEFT_UP,
    VERT_RIGHT_DOWN, VERT_RIGHT_UP, CHARSET_MAX, D_DECIMAL, D_MINUS, D_ONE, D_UNKNOWN, SSOCR_BLACK,
};
use crate::charset::init_charset;
use crate::imgproc::{get_lum, is_pixel_set};

use anyhow::Result;
use image::{Rgba, RgbaImage};

/// Draws a horizontal line on the given image.
///
/// # Arguments
/// * `img` - Mutable reference to the `RgbaImage` to draw on.
/// * `x1` - Starting X coordinate.
/// * `x2` - Ending X coordinate.
/// * `y` - Y coordinate of the horizontal line.
/// * `color` - RGBA color of the line.
fn draw_horizontal_line(img: &mut RgbaImage, mut x1: i32, mut x2: i32, y: i32, color: Rgba<u8>) {
    if y < 0 || y >= img.height() as i32 {
        return;
    }
    if x1 > x2 {
        std::mem::swap(&mut x1, &mut x2);
    }
    let w = img.width() as i32;
    for x in x1..=x2 {
        if x >= 0 && x < w {
            img.put_pixel(x as u32, y as u32, color);
        }
    }
}

/// Draws a vertical line on the given image.
///
/// # Arguments
/// * `img` - Mutable reference to the `RgbaImage` to draw on.
/// * `x` - X coordinate of the vertical line.
/// * `y1` - Starting Y coordinate.
/// * `y2` - Ending Y coordinate.
/// * `color` - RGBA color of the line.
fn draw_vertical_line(img: &mut RgbaImage, x: i32, mut y1: i32, mut y2: i32, color: Rgba<u8>) {
    if x < 0 || x >= img.width() as i32 {
        return;
    }
    if y1 > y2 {
        std::mem::swap(&mut y1, &mut y2);
    }
    let h = img.height() as i32;
    for y in y1..=y2 {
        if y >= 0 && y < h {
            img.put_pixel(x as u32, y as u32, color);
        }
    }
}

/// Draws a rectangle outline on the given image.
///
/// # Arguments
/// * `img` - Mutable reference to the `RgbaImage` to draw on.
/// * `x1` - Left X coordinate.
/// * `y1` - Top Y coordinate.
/// * `x2` - Right X coordinate.
/// * `y2` - Bottom Y coordinate.
/// * `color` - RGBA color of the rectangle outline.
fn draw_rectangle(img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32, color: Rgba<u8>) {
    draw_horizontal_line(img, x1, x2, y1, color);
    draw_horizontal_line(img, x1, x2, y2, color);
    draw_vertical_line(img, x1, y1, y2, color);
    draw_vertical_line(img, x2, y1, y2, color);
}

/// Scans a segment of pixels (horizontally or vertically) in the image to count
/// how many pixels match the threshold configured for foreground.
///
/// If debug image logging is enabled, matched pixels are painted with `d_color`.
///
/// # Arguments
/// * `debug_image` - Optional mutable reference to a debug image.
/// * `image` - Reference to the source processed `RgbaImage`.
/// * `x` - Starting X coordinate.
/// * `y` - Starting Y coordinate.
/// * `len` - Length of the scan line.
/// * `dir` - Direction to scan (Horizontal or Vertical).
/// * `d_color` - Debug color to paint the pixels.
/// * `thresh` - Threshold percent for luminance checking.
/// * `lt` - The type of luminance algorithm to use.
/// * `flags` - Configuration flags containing debug image flag.
/// * `fg` - Foreground color (SSOCR_BLACK or SSOCR_WHITE).
///
/// # Returns
/// The number of pixels matching the threshold along the scanline.
#[allow(clippy::too_many_arguments)]
fn scanline(
    debug_image: &mut Option<RgbaImage>,
    image: &RgbaImage,
    x: i32,
    y: i32,
    len: i32,
    dir: Direction,
    d_color: Rgba<u8>,
    thresh: f64,
    lt: LuminanceType,
    flags: u32,
    fg: u8,
) -> u32 {
    let mut found_pixels = 0;
    let start = if dir == Direction::Horizontal { x } else { y };
    let end = start + len;
    let width = image.width() as i32;
    let height = image.height() as i32;

    for i in start..=end {
        let (ix, iy) = if dir == Direction::Horizontal {
            (i, y)
        } else {
            (x, i)
        };
        if ix >= 0 && ix < width && iy >= 0 && iy < height {
            let color = image.get_pixel(ix as u32, iy as u32);
            let lum = get_lum(color, lt);
            if is_pixel_set(lum, thresh, fg) {
                if flags & defines::USE_DEBUG_IMAGE != 0
                    && let Some(debug_img) = debug_image {
                        debug_img.put_pixel(ix as u32, iy as u32, d_color);
                    }
                found_pixels += 1;
            }
        }
    }
    found_pixels
}

/// Helper function to output multiple spaces to stderr for debug/ASCII art indentation.
///
/// # Arguments
/// * `n` - Number of spaces to print.
fn eprint_spaces(n: i32) {
    for _ in 0..n {
        eprint!(" ");
    }
}

/// Runs the Seven Segment OCR engine on a processed image.
///
/// Returns the recognized string representation of the segments.
///
/// ### Overview of the OCR Execution Flow:
/// 1. **Initialization & Debug Setup**: Clones the original image for debugging if required, and determines the scanning states.
/// 2. **Horizontal Segmentation**: Scans column-by-column to detect intervals of foreground pixels, marking the start (`x1`) and end (`x2`) of potential digits.
/// 3. **Vertical Boundary Detection**: For each digit, scans rows vertically within `[x1, x2]` to detect the top (`y1`) and bottom (`y2`) bounds.
/// 4. **Size Filtering**: Excludes candidate digits smaller than configured minimum dimensions (`min_char_w`, `min_char_h`).
/// 5. **Digit Count Validation**: Asserts that the total number of detected digits matches the expected configuration constraints.
/// 6. **Simple Character Recognition**: Quickly identifies obvious characters (digit '1', decimal points, and minus signs) by aspect ratio.
/// 7. **Scanline-Based Recognition**: Performs vertical and horizontal scanlines on remaining `D_UNKNOWN` digits to detect which of the 7 segments are active.
/// 8. **Space Detection**: Computes distances between adjacent digits and inserts spacing characters where gaps exceed the threshold.
/// 9. **ASCII Art Output**: Outputs a textual LED 7-segment visualization of the detected digits to stderr for troubleshooting.
/// 10. **Translation & Formatting**: Translates the active segment masks to ASCII characters, formats output string, and saves the debug image.
///
/// # Arguments
/// * `image` - The processed image to scan.
/// * `thresh` - The threshold percent (adapted or global).
/// * `config` - The configuration options.
pub fn run_ocr(image: &RgbaImage, thresh: f64, config: &Config) -> Result<String> {
    // Initialization & Debug Setup
    let mut debug_image = if config.flags & defines::USE_DEBUG_IMAGE != 0 {
        Some(image.clone())
    } else {
        None
    };

    if config.flags & defines::DEBUG_OUTPUT != 0 {
        eprintln!("starting image segmentation");
        eprintln!("starting horizontal partitioning");
    }

    let w = image.width() as i32;
    let h = image.height() as i32;

    let mut digits = Vec::new();
    let mut state = if config.foreground == SSOCR_BLACK {
        FIND_DARK
    } else {
        FIND_LIGHT
    };
    let mut current_digit = DigitStruct::default();

    let find_fg = if config.foreground == SSOCR_BLACK {
        DARK
    } else {
        LIGHT
    };
    let find_bg = if config.foreground == SSOCR_BLACK {
        LIGHT
    } else {
        DARK
    };
    let find_fg_state = if config.foreground == SSOCR_BLACK {
        FIND_DARK
    } else {
        FIND_LIGHT
    };
    let find_bg_state = if config.foreground == SSOCR_BLACK {
        FIND_LIGHT
    } else {
        FIND_DARK
    };

    // Horizontal Segmentation (Column scanning)
    for i in 0..w {
        let mut found_pixels = 0;
        for j in 0..h {
            let color = image.get_pixel(i as u32, j as u32);
            let lum = get_lum(color, config.lt);
            if is_pixel_set(lum, thresh, config.foreground) {
                found_pixels += 1;
            }
        }
        let is_fg_col = found_pixels > config.ignore_pixels;

        if state == find_fg_state && is_fg_col {
            if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(
                    " start of potential digit {} in image column {}",
                    digits.len(),
                    i
                );
            }
            current_digit.x1 = i;
            current_digit.y1 = 0;
            if config.flags & defines::USE_DEBUG_IMAGE != 0
                && let Some(debug_img) = &mut debug_image {
                    draw_vertical_line(debug_img, i, 0, h - 1, Rgba([255, 0, 0, 255]));
                }
            state = find_bg_state;
        } else if state == find_bg_state && !is_fg_col {
            if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(
                    " end of potential digit {} in image column {}",
                    digits.len(),
                    i
                );
            }
            current_digit.x2 = i;
            current_digit.y2 = h - 1;
            digits.push(current_digit.clone());
            if config.flags & defines::USE_DEBUG_IMAGE != 0
                && let Some(debug_img) = &mut debug_image {
                    draw_vertical_line(debug_img, i, 0, h - 1, Rgba([0, 0, 255, 255]));
                }
            state = find_fg_state;
        }
    }

    if state == find_bg_state {
        if config.flags & defines::DEBUG_OUTPUT != 0 {
            eprintln!(
                " end of potential digit {} in image column {}",
                digits.len(),
                w - 1
            );
        }
        current_digit.x2 = w - 1;
        current_digit.y2 = h - 1;
        digits.push(current_digit.clone());
    }

    if config.flags & defines::DEBUG_OUTPUT != 0 {
        eprintln!("horizontal partitioning found {} digit(s)", digits.len());
        eprintln!("looking for upper and lower digit boundaries");
    }

    // Vertical Boundary Detection for each digit
    for digit in &mut digits {
        let mut found_top = false;
        let mut state = find_fg_state;
        for j in 0..h {
            let mut row = UNKNOWN;
            let mut found_pixels = 0;
            for i in digit.x1..=digit.x2 {
                let color = image.get_pixel(i as u32, j as u32);
                let lum = get_lum(color, config.lt);
                if is_pixel_set(lum, thresh, config.foreground) {
                    found_pixels += 1;
                    if found_pixels > config.ignore_pixels {
                        row = find_fg;
                    }
                } else if row == UNKNOWN {
                    row = find_bg;
                }
            }

            if state == find_fg_state && row == find_fg {
                if found_top {
                    digit.y2 = j;
                    state = find_bg_state;
                    if config.flags & defines::USE_DEBUG_IMAGE != 0
                        && let Some(debug_img) = &mut debug_image {
                            draw_horizontal_line(
                                debug_img,
                                digit.x1,
                                digit.x2,
                                digit.y2,
                                Rgba([0, 255, 0, 255]),
                            );
                        }
                } else {
                    digit.y1 = j;
                    found_top = true;
                    state = find_bg_state;
                    if config.flags & defines::USE_DEBUG_IMAGE != 0
                        && let Some(debug_img) = &mut debug_image {
                            draw_horizontal_line(
                                debug_img,
                                digit.x1,
                                digit.x2,
                                digit.y1,
                                Rgba([0, 255, 0, 255]),
                            );
                        }
                }
            } else if state == find_bg_state && row == find_bg {
                digit.y2 = j;
                state = find_fg_state;
                if config.flags & defines::USE_DEBUG_IMAGE != 0
                    && let Some(debug_img) = &mut debug_image {
                        draw_horizontal_line(
                            debug_img,
                            digit.x1,
                            digit.x2,
                            digit.y2,
                            Rgba([0, 255, 0, 255]),
                        );
                    }
            }
        }

        if state == find_bg_state {
            digit.y2 = h - 1;
            if config.flags & defines::USE_DEBUG_IMAGE != 0
                && let Some(debug_img) = &mut debug_image {
                    draw_horizontal_line(
                        debug_img,
                        digit.x1,
                        digit.x2,
                        digit.y2,
                        Rgba([0, 255, 0, 255]),
                    );
                }
        }
    }

    if config.flags & defines::DEBUG_OUTPUT != 0 {
        eprintln!("image segmentation found {} potential digits", digits.len());
    }

    // Filter out too small digits
    if config.min_char_w > 1 || config.min_char_h > 1 {
        let mut filtered_digits = Vec::new();
        for (d, digit) in digits.iter().enumerate() {
            let width = digit.x2 - digit.x1;
            let height = digit.y2 - digit.y1;
            if width >= config.min_char_w && height >= config.min_char_h {
                if config.flags & defines::DEBUG_OUTPUT != 0 {
                    eprintln!(" keeping sufficiently large digit {}", d);
                }
                filtered_digits.push(digit.clone());
            } else if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(" dropping too small potential digit {}", d);
            }
        }
        if config.flags & defines::DEBUG_OUTPUT != 0 {
            eprintln!(
                "keeping {} of {} potential digits",
                filtered_digits.len(),
                digits.len()
            );
        }
        if filtered_digits.is_empty() {
            anyhow::bail!("no sufficiently large digits found");
        }
        digits = filtered_digits;
    }

    // Validate expected number of digits
    if config.expected_digits_min > -1
        && ((digits.len() as i32) < config.expected_digits_min
            || (digits.len() as i32) > config.expected_digits_max)
    {
        let err_msg = if config.expected_digits_min != config.expected_digits_max {
            format!(
                "expected between {} and {} digits, but found {}",
                config.expected_digits_min,
                config.expected_digits_max,
                digits.len()
            )
        } else {
            format!(
                "expected {} digit{}, but found {}",
                config.expected_digits_min,
                if config.expected_digits_min > 1 { "s" } else { "" },
                digits.len()
            )
        };
        if let Some(debug_img) = &debug_image
            && let Some(ref debug_file) = config.debug_image_file {
                debug_img.save(debug_file).ok();
            }
        anyhow::bail!("{}", err_msg);
    }

    if config.flags & defines::DEBUG_OUTPUT != 0 {
        eprintln!("image segmentation found {} digits", digits.len());
    }

    // Draw gray boundary rectangles around all recognized digits in the debug image
    if config.flags & defines::USE_DEBUG_IMAGE != 0
        && let Some(debug_img) = &mut debug_image {
            for digit in &digits {
                draw_rectangle(
                    debug_img,
                    digit.x1,
                    digit.y1,
                    digit.x2,
                    digit.y2,
                    Rgba([128, 128, 128, 255]),
                );
            }
        }

    let mut max_dig_w = 0;
    let mut max_dig_h = 0;
    for digit in &digits {
        max_dig_w = max_dig_w.max(digit.x2 - digit.x1);
        max_dig_h = max_dig_h.max(digit.y2 - digit.y1);
    }

    if config.flags & defines::DEBUG_OUTPUT != 0 {
        eprintln!(
            "digits are at most {} pixels wide and {} pixels high",
            max_dig_w, max_dig_h
        );
        eprintln!("found {} digits", digits.len());
        for (d, digit) in digits.iter().enumerate() {
            let width = digit.x2 - digit.x1;
            let height = digit.y2 - digit.y1;
            eprintln!(
                "digit {}: ({},{}) -> ({},{}), width: {} height: {}",
                d, digit.x1, digit.y1, digit.x2, digit.y2, width, height
            );
            if width == 0 {
                eprintln!("  height/width (int): NaN, max_dig_w/width (int): NaN, ");
            } else {
                eprintln!(
                    "  height/width (int): {}, max_dig_w/width (int): {}, ",
                    height / width,
                    max_dig_w / width
                );
            }
            if height == 0 {
                eprintln!("max_dig_h/height (int): NaN");
            } else {
                eprintln!("max_dig_h/height (int): {}", max_dig_h / height);
            }
        }
    }

    // Identify simple/unusual characters ('1', Decimal points, Minus signs)

    // A: Look for digit '1'
    // Usually, a '1' is extremely narrow, having a high height-to-width ratio.
    if config.flags & defines::DEBUG_OUTPUT != 0 {
        eprintln!("looking for digit 1");
    }
    for (d, digit) in digits.iter_mut().enumerate() {
        let width = digit.x2 - digit.x1;
        let height = digit.y2 - digit.y1;
        if width < config.min_segment {
            if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(" skipping too narrow digit {} with width {}", d, width);
            }
            continue;
        }
        if (height as f64 + 0.5) / (width as f64) > config.one_ratio as f64 {
            if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(
                    " digit {} is a 1 (height/width = {}/{} = (int) {})",
                    d,
                    height,
                    width,
                    height / width
                );
            }
            digit.digit = D_ONE;
        }
    }

    // B: Look for decimal points
    // A decimal point is small in both width and height relative to the maximum digit size.
    if config.flags & defines::DEBUG_OUTPUT != 0 {
        eprintln!("looking for decimal points");
    }
    for (d, digit) in digits.iter_mut().enumerate() {
        let width = digit.x2 - digit.x1;
        let height = digit.y2 - digit.y1;
        if width == 0 || height == 0 {
            if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(" skipping digit {} with zero width or height", d);
            }
            continue;
        }
        if digit.digit == D_UNKNOWN
            && max_dig_h / height > config.dec_h_ratio
            && max_dig_w / width > config.dec_w_ratio
        {
            digit.digit = D_DECIMAL;
            if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(" digit {} is a decimal point", d);
            }
        }
    }

    // C: Look for minus signs
    // A minus sign is wide but short (low height, high width-to-height ratio).
    if config.flags & defines::DEBUG_OUTPUT != 0 {
        eprintln!("looking for minus signs");
    }
    for (d, digit) in digits.iter_mut().enumerate() {
        let width = digit.x2 - digit.x1;
        let height = digit.y2 - digit.y1;
        if height < config.min_segment {
            if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(" skipping too short digit {} with height {}", d, height);
            }
            continue;
        }
        if digit.digit == D_UNKNOWN && width / height >= config.minus_ratio {
            digit.digit = D_MINUS;
            if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(
                    " digit {} is a minus (width/height = {}/{} = (int) {})",
                    d,
                    width,
                    height,
                    width / height
                );
            }
        }
    }

    // D: Special case: widest digit is a '1'
    // If the maximum digit width corresponds to a '1', we perform an extra decimal point check
    // since the standard ratio threshold might not hold.
    if config.flags & defines::DEBUG_OUTPUT != 0 {
        eprintln!("checking for special case of a one as widest character");
    }
    let mut widest_dig_is_one = false;
    for digit in &digits {
        let width = digit.x2 - digit.x1;
        let height = digit.y2 - digit.y1;
        if width == 0 || height == 0 {
            continue;
        }
        if digit.digit == D_ONE && width >= max_dig_w {
            widest_dig_is_one = true;
            if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(" widest digit is a one -> additional decimal point search");
            }
            break;
        }
    }

    if widest_dig_is_one {
        for (d, digit) in digits.iter_mut().enumerate() {
            let width = digit.x2 - digit.x1;
            let height = digit.y2 - digit.y1;
            if width == 0 || height == 0 {
                continue;
            }
            if digit.digit == D_UNKNOWN && max_dig_h / height > config.dec_h_ratio {
                digit.digit = D_DECIMAL;
                if config.flags & defines::DEBUG_OUTPUT != 0 {
                    eprintln!(" digit {} is a decimal point", d);
                }
            }
        }
    }

    // Scanline-Based Recognition for Remaining Digits
    if config.flags & defines::DEBUG_OUTPUT != 0 {
        eprintln!("starting scanline based recognition for remaining digits");
    }

    for (d, digit) in digits.iter_mut().enumerate() {
        let width = digit.x2 - digit.x1;
        let height = digit.y2 - digit.y1;

        if width < config.min_segment || height < config.min_segment {
            if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(" skipping digit {} smaller than minimum segment", d);
            }
            continue;
        }

        if digit.digit == D_UNKNOWN {
            let middle = (digit.x1 + digit.x2) / 2;
            let quarter = digit.y1 + height / 4;
            let three_quarters = digit.y1 + 3 * height / 4;

            // Check HORIZ_UP (Top horizontal segment)
            let found = scanline(
                &mut debug_image,
                &image,
                middle,
                digit.y1,
                height / 3,
                Direction::Vertical,
                Rgba([255, 0, 0, 255]),
                thresh,
                config.lt,
                config.flags,
                config.foreground,
            );
            if found >= config.need_pixels as u32 {
                digit.digit |= HORIZ_UP;
            }

            // Check HORIZ_MID (Middle horizontal segment)
            let found = scanline(
                &mut debug_image,
                &image,
                middle,
                digit.y1 + height / 3,
                height / 3,
                Direction::Vertical,
                Rgba([0, 255, 0, 255]),
                thresh,
                config.lt,
                config.flags,
                config.foreground,
            );
            if found >= config.need_pixels as u32 {
                digit.digit |= HORIZ_MID;
            }

            // Check HORIZ_DOWN (Bottom horizontal segment)
            let found = scanline(
                &mut debug_image,
                &image,
                middle,
                digit.y1 + 2 * height / 3,
                height / 3,
                Direction::Vertical,
                Rgba([0, 0, 255, 255]),
                thresh,
                config.lt,
                config.flags,
                config.foreground,
            );
            if found >= config.need_pixels as u32 {
                digit.digit |= HORIZ_DOWN;
            }

            // Check VERT_LEFT_UP (Top left vertical segment)
            let found = scanline(
                &mut debug_image,
                &image,
                digit.x1,
                quarter,
                width / 2,
                Direction::Horizontal,
                Rgba([255, 0, 0, 255]),
                thresh,
                config.lt,
                config.flags,
                config.foreground,
            );
            if found >= config.need_pixels as u32 {
                digit.digit |= VERT_LEFT_UP;
            }

            // Check VERT_RIGHT_UP (Top right vertical segment)
            let found = scanline(
                &mut debug_image,
                &image,
                middle + 1,
                quarter,
                width / 2 - 1,
                Direction::Horizontal,
                Rgba([0, 255, 0, 255]),
                thresh,
                config.lt,
                config.flags,
                config.foreground,
            );
            if found >= config.need_pixels as u32 {
                digit.digit |= VERT_RIGHT_UP;
            }

            // Check VERT_LEFT_DOWN (Bottom left vertical segment)
            let found = scanline(
                &mut debug_image,
                &image,
                digit.x1,
                three_quarters,
                width / 2,
                Direction::Horizontal,
                Rgba([255, 0, 0, 255]),
                thresh,
                config.lt,
                config.flags,
                config.foreground,
            );
            if found >= config.need_pixels as u32 {
                digit.digit |= VERT_LEFT_DOWN;
            }

            // Check VERT_RIGHT_DOWN (Bottom right vertical segment)
            let found = scanline(
                &mut debug_image,
                &image,
                middle + 1,
                three_quarters,
                width / 2 - 1,
                Direction::Horizontal,
                Rgba([0, 255, 0, 255]),
                thresh,
                config.lt,
                config.flags,
                config.foreground,
            );
            if found >= config.need_pixels as u32 {
                digit.digit |= VERT_RIGHT_DOWN;
            }
        }
    }

    // Space Check
    if (config.flags & defines::PRINT_SPACES != 0) && digits.len() > 2 {
        if config.flags & defines::DEBUG_OUTPUT != 0 {
            eprintln!("looking for white space");
        }

        let mut min_dst = digits[1].x2 - digits[0].x2;
        let mut dst_sum = min_dst;

        if config.flags & defines::DEBUG_OUTPUT != 0 {
            eprintln!(" distance between digits 0 and 1 is {}", min_dst);
        }

        for i in 2..digits.len() {
            let cur_dst = digits[i].x2 - digits[i - 1].x2;
            if config.flags & defines::DEBUG_OUTPUT != 0 {
                eprintln!(
                    " distance between digits {} and {} is {}",
                    i - 1,
                    i,
                    cur_dst
                );
            }
            if cur_dst < min_dst {
                min_dst = cur_dst;
            }
            dst_sum += cur_dst;
        }

        let avg_dst = dst_sum / (digits.len() - 1) as i32;
        let base_dst = if config.flags & defines::SPC_USE_AVG_DST != 0 {
            avg_dst
        } else {
            min_dst
        };
        let base_dst = base_dst.max(1);

        if config.flags & defines::DEBUG_OUTPUT != 0 {
            eprintln!(" minimum digit distance: {}", min_dst);
            eprintln!(" average digit distance: {}", avg_dst);
            eprintln!(
                " adding spaces for distance greater than: {}",
                (config.spc_fac * base_dst as f64) as i32
            );
        }

        for i in 0..(digits.len() - 1) {
            let num_spc = ((digits[i + 1].x2 - digits[i].x2) as f64
                / (config.spc_fac * base_dst as f64)) as i32;
            if num_spc > 0 {
                if config.flags & defines::DEBUG_OUTPUT != 0 {
                    eprintln!(" adding {} space character(s) after digit {}", num_spc, i);
                }
                digits[i].spaces = num_spc;
            }
        }
    }

    // ASCII Art output for debugging
    if config.flags & (defines::DEBUG_OUTPUT | defines::ASCII_ART_SEGMENTS) != 0 {
        eprintln!("Display as seen by ssocr:");
        // top row
        for digit in &digits {
            eprint!("  ");
            if digit.digit & HORIZ_UP != 0 {
                eprint!("_");
            } else {
                eprint!(" ");
            }
            eprint!(" ");
            eprint_spaces(digit.spaces * 3);
        }
        eprintln!();
        // middle row
        for digit in &digits {
            eprint!(" ");
            if digit.digit & VERT_LEFT_UP != 0 {
                eprint!("|");
            } else {
                eprint!(" ");
            }
            if digit.digit & HORIZ_MID != 0 || digit.digit == D_MINUS {
                eprint!("_");
            } else {
                eprint!(" ");
            }
            if digit.digit & VERT_RIGHT_UP != 0 {
                eprint!("|");
            } else {
                eprint!(" ");
            }
            eprint_spaces(digit.spaces * 3);
        }
        eprintln!();
        // bottom row
        for digit in &digits {
            eprint!(" ");
            if digit.digit & VERT_LEFT_DOWN != 0 {
                eprint!("|");
            } else {
                eprint!(" ");
            }
            if digit.digit & HORIZ_DOWN != 0 {
                eprint!("_");
            } else if digit.digit == D_DECIMAL {
                eprint!(".");
            } else {
                eprint!(" ");
            }
            if digit.digit & VERT_RIGHT_DOWN != 0 {
                eprint!("|");
            } else {
                eprint!(" ");
            }
            eprint_spaces(digit.spaces * 3);
        }
        eprintln!("\n");
    }

    // Translate detected segments to character result
    let mut result = String::new();
    if config.flags & defines::PRINT_AS_HEX != 0 {
        for (i, digit) in digits.iter().enumerate() {
            if i > 0 {
                result.push(':');
            }
            result.push_str(&format!("{:02x}", digit.digit));
            for _ in 0..digit.spaces {
                result.push(' ');
            }
        }
    } else {
        let charset_array = init_charset(config.charset);
        for digit in &digits {
            let mut c = '_';
            if (digit.digit as usize) <= CHARSET_MAX {
                c = charset_array[digit.digit as usize];
            }
            if !(c == '.' && (config.flags & OMIT_DECIMAL != 0)) {
                result.push(c);
            }
            for _ in 0..digit.spaces {
                result.push(' ');
            }
        }
    }

    // Save debug image if requested
    if let Some(ref debug_file) = config.debug_image_file
        && let Some(debug_img) = &debug_image {
            debug_img.save(debug_file)?;
        }

    Ok(result)
}
