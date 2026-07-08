//! Digit segmentation and boundary scanning logic.

use crate::constants::{
    Config, DigitStruct,
    DARK, FIND_DARK, FIND_LIGHT, LIGHT, UNKNOWN, SSOCR_BLACK,
};
use crate::imgproc::utils::{get_lum, is_pixel_set};
use image::{Rgba, RgbaImage};

/// Draws a horizontal line on the image in a given color.
pub fn draw_horizontal_line(img: &mut RgbaImage, mut x1: i32, mut x2: i32, y: i32, color: Rgba<u8>) {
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

/// Draws a vertical line on the image in a given color.
pub fn draw_vertical_line(img: &mut RgbaImage, x: i32, mut y1: i32, mut y2: i32, color: Rgba<u8>) {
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

/// Draws a rectangle on the image in a given color.
pub fn draw_rectangle(img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32, color: Rgba<u8>) {
    draw_horizontal_line(img, x1, x2, y1, color);
    draw_horizontal_line(img, x1, x2, y2, color);
    draw_vertical_line(img, x1, y1, y2, color);
    draw_vertical_line(img, x2, y1, y2, color);
}

/// Segment columns horizontally to identify potential digit columns.
pub fn segment_columns(
    image: &RgbaImage,
    thresh: f64,
    config: &Config,
    debug_image: &mut Option<RgbaImage>,
) -> Vec<DigitStruct> {
    let w = image.width() as i32;
    let h = image.height() as i32;

    let mut digits = Vec::new();
    let mut state = if config.foreground == SSOCR_BLACK {
        FIND_DARK
    } else {
        FIND_LIGHT
    };
    let mut current_digit = DigitStruct::default();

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
            if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                eprintln!(
                    " start of potential digit {} in image column {}",
                    digits.len(),
                    i
                );
            }
            current_digit.x1 = i;
            current_digit.y1 = 0;
            if config.flags & crate::constants::USE_DEBUG_IMAGE != 0
                && let Some(debug_img) = debug_image {
                    draw_vertical_line(debug_img, i, 0, h - 1, Rgba([255, 0, 0, 255]));
                }
            state = find_bg_state;
        } else if state == find_bg_state && !is_fg_col {
            if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                eprintln!(
                    " end of potential digit {} in image column {}",
                    digits.len(),
                    i
                );
            }
            current_digit.x2 = i;
            current_digit.y2 = h - 1;
            digits.push(current_digit.clone());
            if config.flags & crate::constants::USE_DEBUG_IMAGE != 0
                && let Some(debug_img) = debug_image {
                    draw_vertical_line(debug_img, i, 0, h - 1, Rgba([0, 0, 255, 255]));
                }
            state = find_fg_state;
        }
    }

    if state == find_bg_state {
        if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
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

    digits
}

/// Detects upper and lower boundaries for each digit region (vertical bounds scanning).
pub fn find_digit_bounds(
    image: &RgbaImage,
    thresh: f64,
    config: &Config,
    digits: &mut [DigitStruct],
    debug_image: &mut Option<RgbaImage>,
) {
    let h = image.height() as i32;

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

    for digit in digits {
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
                    if config.flags & crate::constants::USE_DEBUG_IMAGE != 0
                        && let Some(debug_img) = debug_image {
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
                    if config.flags & crate::constants::USE_DEBUG_IMAGE != 0
                        && let Some(debug_img) = debug_image {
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
                if config.flags & crate::constants::USE_DEBUG_IMAGE != 0
                    && let Some(debug_img) = debug_image {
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
            if config.flags & crate::constants::USE_DEBUG_IMAGE != 0
                && let Some(debug_img) = debug_image {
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
}
