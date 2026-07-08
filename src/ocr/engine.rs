//! Core Seven Segment OCR engine implementation coordinator.

use crate::constants::{
    Config, CHARSET_MAX, D_UNKNOWN, OMIT_DECIMAL,
    init_charset,
};
use crate::ocr::{segmentation, classifier, spaces, ascii_art};
use crate::ocr::OcrEngine;

use anyhow::Result;
use image::{Rgba, RgbaImage};

impl OcrEngine for RgbaImage {
    fn run_ocr(&self, thresh: f64, config: &Config) -> Result<String> {
        // Initialization & Debug Setup
        let mut debug_image = if config.flags & crate::constants::USE_DEBUG_IMAGE != 0 {
            Some(self.clone())
        } else {
            None
        };

        if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
            eprintln!("starting image segmentation");
            eprintln!("starting horizontal partitioning");
        }

        // Column-based horizontal partitioning
        let mut digits = segmentation::segment_columns(self, thresh, config, &mut debug_image);

        if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
            eprintln!("horizontal partitioning found {} digit(s)", digits.len());
            eprintln!("looking for upper and lower digit boundaries");
        }

        // Row-based vertical boundary detection
        segmentation::find_digit_bounds(self, thresh, config, &mut digits, &mut debug_image);

        if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
            eprintln!("image segmentation found {} potential digits", digits.len());
        }

        // Filter digit candidates based on dimensions
        let mut filtered_digits = Vec::new();
        for (d, digit) in digits.iter().enumerate() {
            let width = digit.x2 - digit.x1;
            let height = digit.y2 - digit.y1;
            if width >= config.min_char_w && height >= config.min_char_h {
                if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                    eprintln!(" keeping sufficiently large digit {}", d);
                }
                filtered_digits.push(digit.clone());
            } else if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                eprintln!(" dropping too small potential digit {}", d);
            }
        }
        if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
            eprintln!(
                "keeping {} of {} potential digits",
                filtered_digits.len(),
                digits.len()
            );
        }
        digits = filtered_digits;

        // Check expected digit count bounds
        if config.expected_digits_min >= 0 && (digits.len() as i32) < config.expected_digits_min {
            let err_msg = format!(
                "found too few digits (found {}, expected at least {})",
                digits.len(),
                config.expected_digits_min
            );
            return Err(anyhow::anyhow!(err_msg));
        }
        if config.expected_digits_max >= 0 && (digits.len() as i32) > config.expected_digits_max {
            let err_msg = format!(
                "found too many digits (found {}, expected at most {})",
                digits.len(),
                config.expected_digits_max
            );
            return Err(anyhow::anyhow!(err_msg));
        }

        if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
            eprintln!("image segmentation found {} digits", digits.len());
        }

        // Draw final detected rectangles on debug image if enabled
        if config.flags & crate::constants::USE_DEBUG_IMAGE != 0
            && let Some(debug_img) = &mut debug_image {
                for digit in &digits {
                    segmentation::draw_rectangle(
                        debug_img,
                        digit.x1,
                        digit.y1,
                        digit.x2,
                        digit.y2,
                        Rgba([0, 255, 0, 255]),
                    );
                }
            }

        // Calculate maximum dimensions among detected digits
        let mut max_dig_w = 0;
        let mut max_dig_h = 0;
        for digit in &digits {
            max_dig_w = max_dig_w.max(digit.x2 - digit.x1);
            max_dig_h = max_dig_h.max(digit.y2 - digit.y1);
        }

        if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
            eprintln!(
                "digits are at most {} pixels wide and {} pixels high",
                max_dig_w, max_dig_h
            );
        }

        // Identify simple characters like ones, decimal points, and minus signs
        classifier::detect_simple_chars(config, &mut digits, max_dig_w, max_dig_h);

        // Apply scanline segment checks for remaining digits
        if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
            eprintln!("starting scanline based recognition for remaining digits");
        }

        for (d, digit) in digits.iter_mut().enumerate() {
            let width = digit.x2 - digit.x1;
            let height = digit.y2 - digit.y1;

            if width < config.min_segment || height < config.min_segment {
                if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                    eprintln!(" skipping digit {} smaller than minimum segment", d);
                }
                continue;
            }

            if digit.digit == D_UNKNOWN {
                classifier::scan_digit_segments(&mut debug_image, self, config, digit, thresh);
            }
        }

        // Scan for spacing and distance gaps
        spaces::check_digit_spacing(config, &mut digits);

        // Print ASCII art representation if requested
        if config.flags & (crate::constants::DEBUG_OUTPUT | crate::constants::ASCII_ART_SEGMENTS) != 0 {
            ascii_art::print_ascii_art_segments(&digits);
        }

        // Translate segment bitmasks to character string
        let mut result = String::new();
        if config.flags & crate::constants::PRINT_AS_HEX != 0 {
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
}
