//! Digit classification and scanline decoding logic.

use crate::constants::{
    Config, DigitStruct, Direction, LuminanceType,
    HORIZ_DOWN, HORIZ_MID, HORIZ_UP, VERT_LEFT_DOWN, VERT_LEFT_UP,
    VERT_RIGHT_DOWN, VERT_RIGHT_UP, D_DECIMAL, D_MINUS, D_ONE, D_UNKNOWN,
};
use crate::imgproc::utils::{get_lum, is_pixel_set};
use image::{Rgba, RgbaImage};

/// Scanline helper function scanning a line in the image and returning the count of set pixels.
pub fn scanline(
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
                if flags & crate::constants::USE_DEBUG_IMAGE != 0
                    && let Some(debug_img) = debug_image {
                        debug_img.put_pixel(ix as u32, iy as u32, d_color);
                    }
                found_pixels += 1;
            }
        }
    }
    found_pixels
}

/// Identifies simple/unusual characters ('1', Decimal points, Minus signs) based on geometric dimensions.
pub fn detect_simple_chars(
    config: &Config,
    digits: &mut [DigitStruct],
    max_dig_w: i32,
    max_dig_h: i32,
) {
    // A: Look for digit '1'
    if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
        eprintln!("looking for digit 1");
    }
    for (d, digit) in digits.iter_mut().enumerate() {
        let width = digit.x2 - digit.x1;
        let height = digit.y2 - digit.y1;
        if width < config.min_segment {
            if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                eprintln!(" skipping too narrow digit {} with width {}", d, width);
            }
            continue;
        }
        if (height as f64 + 0.5) / (width as f64) > config.one_ratio as f64 {
            if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                eprintln!(
                    " digit {} is a 1 (height/width = {}/{} = (int) {})",
                    d,
                    height,
                    width,
                    ((height as f64 + 0.5) / (width as f64)) as i32
                );
            }
            digit.digit = D_ONE;
        }
    }

    // B: Look for decimal points
    if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
        eprintln!("looking for decimal points");
    }
    for (d, digit) in digits.iter_mut().enumerate() {
        let width = digit.x2 - digit.x1;
        let height = digit.y2 - digit.y1;
        if width == 0 || height == 0 {
            if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                eprintln!(" skipping digit {} with zero width or height", d);
            }
            continue;
        }
        if max_dig_h / height > config.dec_h_ratio
            && max_dig_w / width > config.dec_w_ratio
        {
            digit.digit = D_DECIMAL;
            if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                eprintln!(" digit {} is a decimal point", d);
            }
        }
    }

    // C: Look for minus signs
    if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
        eprintln!("looking for minus signs");
    }
    for (d, digit) in digits.iter_mut().enumerate() {
        let width = digit.x2 - digit.x1;
        let height = digit.y2 - digit.y1;
        if height < config.min_segment {
            if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                eprintln!(" skipping too short digit {} with height {}", d, height);
            }
            continue;
        }
        if digit.digit == D_UNKNOWN && width / height >= config.minus_ratio {
            digit.digit = D_MINUS;
            if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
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
    if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
        eprintln!("checking for special case of a one as widest character");
    }
    let mut widest_dig_is_one = false;
    for digit in digits.iter() {
        let width = digit.x2 - digit.x1;
        let height = digit.y2 - digit.y1;
        if width == 0 || height == 0 {
            continue;
        }
        if digit.digit == D_ONE && width >= max_dig_w {
            widest_dig_is_one = true;
            if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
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
                if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                    eprintln!(" digit {} is a decimal point", d);
                }
            }
        }
    }
}

/// Runs segment scanning for a single digit, building up its active segment bitmask.
pub fn scan_digit_segments(
    debug_image: &mut Option<RgbaImage>,
    image: &RgbaImage,
    config: &Config,
    digit: &mut DigitStruct,
    thresh: f64,
) {
    let width = digit.x2 - digit.x1;
    let height = digit.y2 - digit.y1;

    let middle = (digit.x1 + digit.x2) / 2;
    let quarter = digit.y1 + height / 4;
    let three_quarters = digit.y1 + 3 * height / 4;

    // Check HORIZ_UP (Top horizontal segment)
    let found = scanline(
        debug_image,
        image,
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
        debug_image,
        image,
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
        debug_image,
        image,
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
        debug_image,
        image,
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
        debug_image,
        image,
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
        debug_image,
        image,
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
        debug_image,
        image,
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
