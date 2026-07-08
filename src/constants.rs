//! Constants, configurations, and core structures used across the `ssocr-rs` crate.

pub mod config;
pub mod masks;
pub mod charset_tables;

pub use config::{
    Config, DigitStruct, IntervalStruct, ColorStruct, LuminanceType, Direction, Charset, FgBg,
    NUMBER_OF_DIGITS, DEC_H_RATIO, DEC_W_RATIO, ONE_RATIO, MINUS_RATIO, SPC_FAC, NEED_PIXELS,
    MIN_SEGMENT, MIN_CHAR_W, MIN_CHAR_H, IGNORE_PIXELS, DEBUG_IMAGE_NAME,
    ABSOLUTE_THRESHOLD, DO_ITERATIVE_THRESHOLD, VERBOSE, USE_DEBUG_IMAGE, PROCESS_ONLY,
    PRINT_INFO, ADJUST_GRAY, DEBUG_OUTPUT, ASCII_ART_SEGMENTS, PRINT_AS_HEX, OMIT_DECIMAL,
    PRINT_SPACES, SPC_USE_AVG_DST, ADAPT_AFTER_CROP, SSOCR_BLACK, SSOCR_WHITE,
    SSOCR_DEFAULT_BACKGROUND, SSOCR_DEFAULT_FOREGROUND, MAXRGB,
};
pub use masks::*;
pub use charset_tables::{init_charset, parse_charset};
