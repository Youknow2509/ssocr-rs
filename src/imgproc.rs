//! Image processing operations for Seven Segment OCR.
//!
//! This module defines the core traits (interfaces) for image thresholding,
//! morphology, geometric transformations, and pipeline execution.

use crate::constants::{Direction, LuminanceType, Config};
use image::RgbaImage;

pub mod threshold;
pub mod morphology;
pub mod transform;
pub mod pipeline;
pub mod utils;



/// Trait defining thresholding and color conversion capabilities for images.
pub trait Thresholdable {
    /// Converts the image to monochrome based on a global threshold.
    fn make_mono(&self, thresh: f64, lt: LuminanceType, fg: u8, bg: u8) -> RgbaImage;

    /// Applies local adaptive thresholding over a moving window of size `ww` x `wh`.
    fn dynamic_threshold(&self, t: f64, lt: LuminanceType, ww: i32, wh: i32, fg: u8, bg: u8) -> RgbaImage;

    /// Stretches the luminance values from the interval `[t1, t2]` to `[0, 255]`.
    fn gray_stretch(&self, t1: f64, t2: f64, lt: LuminanceType) -> RgbaImage;

    /// Converts the image to grayscale using the specified luminance formula.
    fn grayscale(&self, lt: LuminanceType) -> RgbaImage;

    /// Inverts the monochrome image (swapping foreground and background colors).
    fn invert(&self, thresh: f64, lt: LuminanceType, fg: u8, bg: u8) -> RgbaImage;

    /// Finds the minimum and maximum luminance values in the image.
    fn get_minmaxval(&self, lt: LuminanceType) -> (f64, f64);

    /// Adjusts the threshold based on image properties and configuration flags.
    fn adapt_threshold(
        &self,
        thresh: f64,
        lt: LuminanceType,
        flags: u32,
        force_update: bool,
        is_adapted: &mut bool,
    ) -> f64;
}

/// Trait defining morphological and neighborhood filter operations.
pub trait Morphology {
    /// Applies a neighbor filter to set foreground/background pixels based on a mask threshold.
    fn set_pixels_filter(&self, thresh: f64, lt: LuminanceType, mask: i32, fg: u8, bg: u8) -> RgbaImage;

    /// Iteratively applies the `set_pixels_filter` function `iter` times.
    fn set_pixels_filter_iter(&self, thresh: f64, lt: LuminanceType, mask: i32, iter: i32, fg: u8, bg: u8) -> RgbaImage;

    /// Performs morphological dilation on the image.
    fn dilation(&self, thresh: f64, lt: LuminanceType, iter: i32, fg: u8, bg: u8) -> RgbaImage;

    /// Performs morphological erosion on the image.
    fn erosion(&self, thresh: f64, lt: LuminanceType, iter: i32, fg: u8, bg: u8) -> RgbaImage;

    /// Performs morphological closing (dilation followed by erosion).
    fn closing(&self, thresh: f64, lt: LuminanceType, iter: i32, fg: u8, bg: u8) -> RgbaImage;

    /// Performs morphological opening (erosion followed by dilation).
    fn opening(&self, thresh: f64, lt: LuminanceType, iter: i32, fg: u8, bg: u8) -> RgbaImage;

    /// Retains pixels only if they have a minimum number of set neighbors.
    fn keep_pixels_filter(&self, thresh: f64, lt: LuminanceType, mask: i32, fg: u8, bg: u8) -> RgbaImage;

    /// Removes isolated foreground pixels.
    fn remove_isolated(&self, thresh: f64, lt: LuminanceType, fg: u8, bg: u8) -> RgbaImage;
}

/// Trait defining geometrical transformation operations on images.
pub trait Transformable {
    /// Crops a subregion from the image.
    fn crop(&self, x: i32, y: i32, w: i32, h: i32) -> RgbaImage;

    /// Shears the image horizontally by a specified offset.
    fn shear(&self, offset: i32, bg: u8) -> RgbaImage;

    /// Rotates the image clockwise by a specified angle in degrees.
    fn rotate(&self, theta_deg: f64, bg: u8) -> RgbaImage;

    /// Mirrors the image horizontally or vertically.
    fn mirror(&self, direction: Direction) -> RgbaImage;

    /// Adds a background-colored border of specified width around the image.
    fn white_border(&self, bdwidth: i32, bg: u8) -> RgbaImage;
}

/// Trait defining the capability to execute a pipeline of image processing commands.
pub trait Pipeline {
    /// Executes the pipeline of image processing commands defined in the config.
    ///
    /// Returns the processed image and the final adapted threshold.
    fn run_pipeline(&self, config: &Config) -> anyhow::Result<(RgbaImage, f64)>;
}
