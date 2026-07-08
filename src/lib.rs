//! `ssocr-rs` is a pure Rust port of the Seven Segment Optical Character Recognition (SSOCR) tool.
//!
//! This library provides modules for image processing, segment definitions, character set definitions,
//! and CLI helper outputs.
//!
//! # Examples
//!
//! ```rust,no_run
//! use ssocr_rs::imgproc::{grayscale, invert, make_mono};
//! use ssocr_rs::defines::{Config, LuminanceType, SSOCR_BLACK, SSOCR_WHITE, THRESHOLD};
//! use ssocr_rs::ocr::run_ocr;
//! use image::open;
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // 1. Read the source image using the image crate
//!     let mut img = open("t1.png")?.to_rgba8();
//!
//!     // 2. Convert the image to grayscale
//!     img = grayscale(&img, LuminanceType::Rec709);
//!
//!     // 3. Invert the image colors (equivalent to the CLI 'invert' command)
//!     img = invert(&img, THRESHOLD, LuminanceType::Rec709, SSOCR_BLACK, SSOCR_WHITE);
//!
//!     // 4. Binarize the image to black & white (equivalent to the CLI 'make_mono' command)
//!     img = make_mono(&img, THRESHOLD, LuminanceType::Rec709, SSOCR_BLACK, SSOCR_WHITE);
//!
//!     // 5. Initialize the OCR configuration
//!     let mut config = Config::default();
//!     config.expected_digits_min = 2; // Equivalent to the -d 2 option
//!     config.expected_digits_max = 2;
//!
//!     // 6. Run the OCR engine directly from the library on the processed image
//!     let result = run_ocr(&img, THRESHOLD, &config)?;
//!     println!("Recognized result: {}", result);
//!
//!     Ok(())
//! }
//! ```

pub mod charset;
pub mod defines;
pub mod help;
pub mod imgproc;
pub mod ocr;
