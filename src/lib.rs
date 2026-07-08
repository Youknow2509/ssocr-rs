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
//! * [`imgproc`]: Contains all image preprocessing filters, operations, and the execution pipeline.
//!   These include thresholding, morphological operations (dilation, erosion, opening, closing),
//!   rotation, shearing, cropping, and other filters to isolate and clean up the digit segments.
//! * [`ocr`]: Implements the core segmentation and recognition logic. It partitions the image
//!   horizontally and vertically, detects character boundaries, checks for active segments,
//!   handles decimal points, minus signs, and spaces, and runs the recognition engine.
//! * [`constants`]: Contains standard configuration structures ([`Config`](constants::Config)), constants
//!   (e.g., segment masks, default thresholds), and enums (like [`LuminanceType`](constants::LuminanceType),
//!   [`Charset`](constants::Charset), [`Direction`](constants::Direction)).
//! * [`cli`]: Console helper functions, option parsers, usage printouts, and version information.
//!
//! # Examples
//!
//! There are two main ways to use the library: using the high-level [`Pipeline`](imgproc::Pipeline)
//! trait to process the image using a sequence of commands (matching the CLI behavior), or using
//! individual traits like [`Thresholdable`](imgproc::Thresholdable) for low-level manual control.
//!
//! ### Example 1: Using the High-Level Pipeline
//!
//! This is the recommended approach as it automatically handles threshold adaptation and applies
//! processing commands in sequence.
//!
//! ```rust,no_run
//! use std::error::Error;
//! use image::open;
//! use ssocr_rs::constants::{Config, THRESHOLD};
//! use ssocr_rs::imgproc::Pipeline;
//! use ssocr_rs::ocr::OcrEngine;
//!
//! fn main() -> Result<(), Box<dyn Error>> {
//!     // Load the input image using the `image` crate.
//!     let img = open("seven_segment_display.png")?.to_rgba8();
//!
//!     // Initialize the OCR configuration with custom expectations and pipeline commands.
//!     let mut config = Config::default();
//!     config.expected_digits_min = 4; // Expect at least 4 digits
//!     config.expected_digits_max = 6; // Expect at most 6 digits
//!     config.commands = vec![
//!         "grayscale".to_string(),
//!         "invert".to_string(),
//!         "make_mono".to_string(),
//!     ];
//!
//!     // Run the image processing pipeline to get the processed image and the final adapted threshold.
//!     let (processed_img, final_thresh) = img.run_pipeline(&config)?;
//!
//!     // Run the OCR engine on the binarized image to recognize the digits.
//!     let recognized_text = processed_img.run_ocr(final_thresh, &config)?;
//!     println!("OCR Result: {}", recognized_text);
//!
//!     Ok(())
//! }
//! ```
//!
//! ### Example 2: Using Low-Level Manual Preprocessing
//!
//! If you prefer to apply image filters manually, you can use the low-level processing traits.
//!
//! ```rust,no_run
//! use std::error::Error;
//! use image::open;
//! use ssocr_rs::constants::{Config, LuminanceType, SSOCR_BLACK, SSOCR_WHITE, THRESHOLD};
//! use ssocr_rs::imgproc::Thresholdable;
//! use ssocr_rs::ocr::OcrEngine;
//!
//! fn main() -> Result<(), Box<dyn Error>> {
//!     // Load the input image using the `image` crate.
//!     let mut img = open("seven_segment_display.png")?.to_rgba8();
//!
//!     // Convert the image to grayscale using the Rec709 luminance formula.
//!     img = img.grayscale(LuminanceType::Rec709);
//!
//!     // Invert the image colors so that foreground segments are in the target state.
//!     img = img.invert(THRESHOLD, LuminanceType::Rec709, SSOCR_BLACK, SSOCR_WHITE);
//!
//!     // Binarize the image to black & white (monochrome).
//!     img = img.make_mono(THRESHOLD, LuminanceType::Rec709, SSOCR_BLACK, SSOCR_WHITE);
//!
//!     // Initialize the OCR configuration with custom expectations.
//!     let mut config = Config::default();
//!     config.expected_digits_min = 4; // Expect at least 4 digits
//!     config.expected_digits_max = 6; // Expect at most 6 digits
//!
//!     // Run the OCR engine to recognize the digits.
//!     let recognized_text = img.run_ocr(THRESHOLD, &config)?;
//!     println!("OCR Result: {}", recognized_text);
//!
//!     Ok(())
//! }
//! ```

pub mod constants;
pub mod cli;
pub mod imgproc;
pub mod ocr;
