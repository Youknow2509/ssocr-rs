//! `ssocr-rs` is a pure Rust port of the Seven Segment Optical Character Recognition (SSOCR) tool.
//!
//! This library allows you to perform optical character recognition (OCR) on images containing seven-segment
//! displays. It replicates the image processing and segmentation algorithms of the original C-based `ssocr`
//! tool, but implemented entirely in safe, pure Rust.
//!
//! # Crate Architecture
//!
//! The crate is structured into several modules, each handling a specific part of the OCR pipeline:
//!
//! * [`imgproc`]: Contains all image preprocessing filters and operations. These include thresholding,
//!   morphological operations (dilation, erosion, opening, closing), rotation, shearing, cropping,
//!   and other filters to isolate and clean up the digit segments.
//! * [`ocr`]: Implements the core segmentation and recognition logic. It partitions the image
//!   horizontally and vertically, detects character boundaries, checks for active segments,
//!   handles decimal points, minus signs, and spaces, and runs the recognition engine.
//! * [`defines`]: Contains standard configuration structures ([`Config`]), constants (e.g., segment masks,
//!   default thresholds), and enums (like [`LuminanceType`], [`Charset`], [`Direction`]).
//! * [`charset`]: Defines character set mappings (such as `full`, `digits`, `decimal`, `hex`, and `tt_robot`)
//!   and maps detected segment bitmasks to character representations.
//! * [`help`]: Helper functions for printing CLI usage and version information.
//!
//! # Examples
//!
//! The following example demonstrates how to read an image, perform standard preprocessing steps
//! (converting to grayscale, inverting, and converting to monochrome/binarized form), configure the
//! OCR settings, and extract the recognized text using the library API:
//!
//! ```rust,no_run
//! use std::error::Error;
//! use image::open;
//! use ssocr_rs::defines::{Config, LuminanceType, SSOCR_BLACK, SSOCR_WHITE, THRESHOLD};
//! use ssocr_rs::imgproc::{grayscale, invert, make_mono};
//! use ssocr_rs::ocr::run_ocr;
//!
//! fn main() -> Result<(), Box<dyn Error>> {
//!     // 1. Load the input image using the `image` crate.
//!     let mut img = open("seven_segment_display.png")?.to_rgba8();
//!
//!     // 2. Convert the image to grayscale using the Rec709 luminance formula.
//!     img = grayscale(&img, LuminanceType::Rec709);
//!
//!     // 3. Invert the image colors so that foreground segments are in the target state.
//!     img = invert(&img, THRESHOLD, LuminanceType::Rec709, SSOCR_BLACK, SSOCR_WHITE);
//!
//!     // 4. Binarize the image to black & white (monochrome).
//!     img = make_mono(&img, THRESHOLD, LuminanceType::Rec709, SSOCR_BLACK, SSOCR_WHITE);
//!
//!     // 5. Initialize the OCR configuration with custom expectations.
//!     let mut config = Config::default();
//!     config.expected_digits_min = 4; // Expect at least 4 digits
//!     config.expected_digits_max = 6; // Expect at most 6 digits
//!
//!     // 6. Run the OCR engine to recognize the digits.
//!     let recognized_text = run_ocr(&img, THRESHOLD, &config)?;
//!     println!("OCR Result: {}", recognized_text);
//!
//!     Ok(())
//! }
//! ```

pub mod charset;
pub mod defines;
pub mod help;
pub mod imgproc;
pub mod ocr;
