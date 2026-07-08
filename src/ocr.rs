//! OCR recognition logic and segment-scanning algorithms.
//!
//! This module defines the core trait (interface) for Seven Segment OCR.

use crate::constants::Config;
use anyhow::Result;

pub mod engine;
pub mod segmentation;
pub mod classifier;
pub mod spaces;
pub mod ascii_art;

/// Trait defining optical character recognition capabilities for images containing seven-segment displays.
pub trait OcrEngine {
    /// Runs the Seven Segment OCR engine on a processed image.
    ///
    /// Returns the recognized string representation of the segments.
    fn run_ocr(&self, thresh: f64, config: &Config) -> Result<String>;
}
