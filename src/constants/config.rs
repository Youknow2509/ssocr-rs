//! Config structs, colors, and enum definitions.

use crate::constants::masks::*;

/// Default number of expected digits to recognize.
pub const NUMBER_OF_DIGITS: i32 = 6;
/// Default maximum height-to-height ratio for a decimal point.
pub const DEC_H_RATIO: i32 = 5;
/// Default maximum width-to-width ratio for a decimal point.
pub const DEC_W_RATIO: i32 = 2;
/// Default height-to-width ratio required to recognize the digit '1'.
pub const ONE_RATIO: i32 = 3;
/// Default width-to-height ratio required to recognize a minus sign.
pub const MINUS_RATIO: i32 = 2;
/// Default multiplier/factor for spacing between digits.
pub const SPC_FAC: f64 = 1.4;
/// Default minimum pixels needed to recognize a segment.
pub const NEED_PIXELS: i32 = 1;
/// Default minimum size of a segment.
pub const MIN_SEGMENT: i32 = 1;
/// Default minimum width of a recognized character/digit.
pub const MIN_CHAR_W: i32 = 1;
/// Default minimum height of a recognized character/digit.
pub const MIN_CHAR_H: i32 = 1;
/// Default number of boundary pixels to ignore when locating characters.
pub const IGNORE_PIXELS: i32 = 0;

/// Default filename for the output debug image.
pub const DEBUG_IMAGE_NAME: &str = "testbild.png";

// Option flags
/// Do not adjust threshold to the average/min/max of the image.
pub const ABSOLUTE_THRESHOLD: u32 = 1;
/// Use the iterative thresholding method to find the optimal global threshold.
pub const DO_ITERATIVE_THRESHOLD: u32 = 1 << 1;
/// Print verbose logging of program execution.
pub const VERBOSE: u32 = 1 << 2;
/// Write intermediate and final debug images to disk.
pub const USE_DEBUG_IMAGE: u32 = 1 << 3;
/// Perform image processing commands only, skipping the OCR step.
pub const PROCESS_ONLY: u32 = 1 << 4;
/// Print additional image dimensions and luminance information.
pub const PRINT_INFO: u32 = 1 << 5;
/// Interpret gray-stretching values as percentages instead of absolute thresholds.
pub const ADJUST_GRAY: u32 = 1 << 6;
/// Output detailed debug tracing information to stdout/stderr.
pub const DEBUG_OUTPUT: u32 = 1 << 7;
/// Print the recognized segments as ASCII art representations.
pub const ASCII_ART_SEGMENTS: u32 = 1 << 8;
/// Format the binary segment output as hexadecimal characters.
pub const PRINT_AS_HEX: u32 = 1 << 9;
/// Omit any detected decimal points from the final output string.
pub const OMIT_DECIMAL: u32 = 1 << 10;
/// Print spaces in the output string if digits are separated by significant distance.
pub const PRINT_SPACES: u32 = 1 << 11;
/// Use average digit distance instead of minimum distance when deciding to insert spaces.
pub const SPC_USE_AVG_DST: u32 = 1 << 12;
/// Perform threshold adaptation after cropping rather than immediately.
pub const ADAPT_AFTER_CROP: u32 = 1 << 13;

/// Black pixel luminance value (usually 0).
pub const SSOCR_BLACK: u8 = 0;
/// White pixel luminance value (usually 255).
pub const SSOCR_WHITE: u8 = 255;
/// Default foreground color value (black).
pub const SSOCR_DEFAULT_FOREGROUND: u8 = SSOCR_BLACK;
/// Default background color value (white).
pub const SSOCR_DEFAULT_BACKGROUND: u8 = SSOCR_WHITE;

/// Maximum RGB value (255.0).
pub const MAXRGB: f64 = 255.0;

/// Represents Foreground (FG) or Background (BG) selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FgBg {
    /// Foreground pixel/region.
    FG,
    /// Background pixel/region.
    BG,
}

/// Formulas/methods for converting color pixels to luminance values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LuminanceType {
    /// Use ITU-R Rec. BT.601-4 formula: 0.299*R + 0.587*G + 0.114*B.
    Rec601,
    /// Use ITU-R Rec. BT.709 formula: 0.2125*R + 0.7154*G + 0.0721*B.
    Rec709,
    /// Linear average: (R + G + B) / 3.0.
    Linear,
    /// Use minimum channel value: min(R, G, B).
    Minimum,
    /// Use maximum channel value: max(R, G, B).
    Maximum,
    /// Extract only the Red channel.
    Red,
    /// Extract only the Green channel.
    Green,
    /// Extract only the Blue channel.
    Blue,
}

/// Scan direction options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Scan along the horizontal axis.
    Horizontal,
    /// Scan along the vertical axis.
    Vertical,
}

/// Supported character sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Charset {
    /// Full character set (digits, minus, hex, and letters).
    Full,
    /// Digits 0-9 only.
    Digits,
    /// Digits 0-9, decimal point, and minus sign.
    Decimal,
    /// Hexadecimal characters (0-9, a-f) plus decimal and minus.
    Hexadecimal,
    /// Special character set for table tennis robot displays.
    TTRobot,
}

/// Structure containing bounding box and OCR segment state of a detected digit.
#[derive(Debug, Clone, Default)]
pub struct DigitStruct {
    /// Bounding box top-left X coordinate.
    pub x1: i32,
    /// Bounding box top-left Y coordinate.
    pub y1: i32,
    /// Bounding box bottom-right X coordinate.
    pub x2: i32,
    /// Bounding box bottom-right Y coordinate.
    pub y2: i32,
    /// Bitmask of active segments.
    pub digit: u8,
    /// Number of blank spaces before this digit.
    pub spaces: i32,
}

/// A numeric range/interval with a minimum and maximum.
#[derive(Debug, Clone, Copy)]
pub struct IntervalStruct {
    /// Minimum value of the range.
    pub min: i32,
    /// Maximum value of the range.
    pub max: i32,
}

/// RGBA color representation helper.
pub struct ColorStruct {
    /// Red component.
    pub r: u8,
    /// Green component.
    pub g: u8,
    /// Blue component.
    pub b: u8,
    /// Alpha channel.
    pub a: u8,
}

/// Global configuration options for the OCR processor.
#[derive(Debug, Clone)]
pub struct Config {
    /// Global threshold value (in percent).
    pub thresh: f64,
    /// Number of active pixels required to count a segment.
    pub need_pixels: i32,
    /// Minimum dimension (width/height) of a segment.
    pub min_segment: i32,
    /// Minimum width of a character bounding box.
    pub min_char_w: i32,
    /// Minimum height of a character bounding box.
    pub min_char_h: i32,
    /// Number of border pixels ignored when segmenting characters.
    pub ignore_pixels: i32,
    /// Minimum expected number of digits.
    pub expected_digits_min: i32,
    /// Maximum expected number of digits.
    pub expected_digits_max: i32,
    /// Height/width ratio threshold to recognize a '1'.
    pub one_ratio: i32,
    /// Width/height ratio threshold to recognize a minus sign.
    pub minus_ratio: i32,
    /// Maximum digit-height to decimal-height ratio to recognize a decimal point.
    pub dec_h_ratio: i32,
    /// Maximum digit-width to decimal-width ratio to recognize a decimal point.
    pub dec_w_ratio: i32,
    /// Space factor factor used to calculate space insertion.
    pub spc_fac: f64,
    /// Path to save the output processed image.
    pub output_file: Option<String>,
    /// Desired file format for the output processed image.
    pub output_fmt: Option<String>,
    /// Path to save the intermediate debug/diagnostic image.
    pub debug_image_file: Option<String>,
    /// Bitmask of options and flag values.
    pub flags: u32,
    /// The formula to use when converting colors to luminance values.
    pub lt: LuminanceType,
    /// The character set to use for OCR.
    pub charset: Charset,
    /// Foreground pixel value (0 for black, 255 for white).
    pub foreground: u8,
    /// Background pixel value (0 for black, 255 for white).
    pub background: u8,
    /// Ordered list of image processing commands to execute.
    pub commands: Vec<String>,
    /// Path to the source input image.
    pub image_file: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            thresh: THRESHOLD,
            need_pixels: NEED_PIXELS,
            min_segment: MIN_SEGMENT,
            min_char_w: MIN_CHAR_W,
            min_char_h: MIN_CHAR_H,
            ignore_pixels: IGNORE_PIXELS,
            expected_digits_min: NUMBER_OF_DIGITS,
            expected_digits_max: NUMBER_OF_DIGITS,
            one_ratio: ONE_RATIO,
            minus_ratio: MINUS_RATIO,
            dec_h_ratio: DEC_H_RATIO,
            dec_w_ratio: DEC_W_RATIO,
            spc_fac: SPC_FAC,
            output_file: None,
            output_fmt: None,
            debug_image_file: None,
            flags: 0,
            lt: LuminanceType::Rec709,
            charset: Charset::Full,
            foreground: SSOCR_DEFAULT_FOREGROUND,
            background: SSOCR_DEFAULT_BACKGROUND,
            commands: Vec::new(),
            image_file: String::new(),
        }
    }
}
