//! `ssocr-rs` is a pure Rust port of the Seven Segment Optical Character Recognition (SSOCR) tool.
//!
//! This library provides modules for image processing, segment definitions, character set definitions,
//! and CLI helper outputs.
//!
//! # Examples
//!
//! ```rust
//! use ssocr_rs::imgproc::{grayscale, make_mono};
//! use ssocr_rs::defines::{LuminanceType, SSOCR_BLACK, SSOCR_WHITE};
//! use image::RgbaImage;
//!
//! // Example: pre-processing an image using the library
//! let img = RgbaImage::new(100, 100);
//! let gray_img = grayscale(&img, LuminanceType::Rec709);
//! let mono_img = make_mono(&gray_img, 50.0, LuminanceType::Rec709, SSOCR_BLACK, SSOCR_WHITE);
//! ```

pub mod charset;
pub mod defines;
pub mod help;
pub mod imgproc;
