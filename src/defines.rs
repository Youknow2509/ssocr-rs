pub const PROG: &str = "ssocr-rs";
pub const VERSION: &str = "2.25.1-rs";

pub const THRESHOLD: f64 = 50.0;

// States
pub const FIND_DARK: i32 = 0;
pub const FIND_LIGHT: i32 = 1;

pub const DARK: i32 = 0;
pub const LIGHT: i32 = 1;
pub const UNKNOWN: i32 = 2;

// Segments
pub const HORIZ_UP: u8 = 1;
pub const VERT_LEFT_UP: u8 = 2;
pub const VERT_RIGHT_UP: u8 = 4;
pub const HORIZ_MID: u8 = 8;
pub const VERT_LEFT_DOWN: u8 = 16;
pub const VERT_RIGHT_DOWN: u8 = 32;
pub const HORIZ_DOWN: u8 = 64;
pub const ALL_SEGS: u8 = 127;
pub const DECIMAL: u8 = 128;
pub const MINUS: u8 = HORIZ_MID;

pub const CHARSET_MAX: usize = 128;

// Digits bitmasks
pub const D_ZERO: u8 = ALL_SEGS & !HORIZ_MID;
pub const D_ONE: u8 = VERT_RIGHT_UP | VERT_RIGHT_DOWN;
pub const D_TWO: u8 = ALL_SEGS & !(VERT_LEFT_UP | VERT_RIGHT_DOWN);
pub const D_THREE: u8 = ALL_SEGS & !(VERT_LEFT_UP | VERT_LEFT_DOWN);
pub const D_FOUR: u8 = ALL_SEGS & !(HORIZ_UP | VERT_LEFT_DOWN | HORIZ_DOWN);
pub const D_FIVE: u8 = ALL_SEGS & !(VERT_RIGHT_UP | VERT_LEFT_DOWN);
pub const D_SIX: u8 = ALL_SEGS & !VERT_RIGHT_UP;
pub const D_SEVEN: u8 = HORIZ_UP | VERT_RIGHT_UP | VERT_RIGHT_DOWN;
pub const D_ALTSEVEN: u8 = VERT_LEFT_UP | D_SEVEN;
pub const D_EIGHT: u8 = ALL_SEGS;
pub const D_NINE: u8 = ALL_SEGS & !VERT_LEFT_DOWN;
pub const D_ALTNINE: u8 = ALL_SEGS & !(VERT_LEFT_DOWN | HORIZ_DOWN);
pub const D_DECIMAL: u8 = DECIMAL;
pub const D_MINUS: u8 = MINUS;
pub const D_HEX_A: u8 = ALL_SEGS & !HORIZ_DOWN;
pub const D_HEX_b: u8 = ALL_SEGS & !(HORIZ_UP | VERT_RIGHT_UP);
pub const D_HEX_C: u8 = ALL_SEGS & !(VERT_RIGHT_UP | HORIZ_MID | VERT_RIGHT_DOWN);
pub const D_HEX_c: u8 = HORIZ_MID | VERT_LEFT_DOWN | HORIZ_DOWN;
pub const D_HEX_d: u8 = ALL_SEGS & !(HORIZ_UP | VERT_LEFT_UP);
pub const D_HEX_E: u8 = ALL_SEGS & !(VERT_RIGHT_UP | VERT_RIGHT_DOWN);
pub const D_HEX_F: u8 = ALL_SEGS & !(VERT_RIGHT_UP | VERT_RIGHT_DOWN | HORIZ_DOWN);
pub const D_U: u8 = D_ZERO & !HORIZ_UP;
pub const D_T: u8 = ALL_SEGS & !(HORIZ_UP | VERT_RIGHT_UP | VERT_RIGHT_DOWN);
pub const D_L: u8 = D_T & !HORIZ_MID;
pub const D_H: u8 = ALL_SEGS & !(HORIZ_UP | HORIZ_DOWN);
pub const D_h: u8 = VERT_LEFT_UP | VERT_LEFT_DOWN | HORIZ_MID | VERT_RIGHT_DOWN;
pub const D_R: u8 = D_ZERO & !(VERT_RIGHT_DOWN | HORIZ_DOWN);
pub const D_ALT_R: u8 = VERT_LEFT_UP | VERT_LEFT_DOWN | HORIZ_UP;
pub const D_r: u8 = VERT_LEFT_DOWN | HORIZ_MID;
pub const D_P: u8 = D_HEX_F | VERT_RIGHT_UP;
pub const D_N: u8 = D_ZERO & !HORIZ_DOWN;
pub const D_n: u8 = VERT_LEFT_DOWN | VERT_RIGHT_DOWN | HORIZ_MID;
pub const D_Y: u8 = ALL_SEGS & !(HORIZ_UP | VERT_LEFT_DOWN);
pub const D_J: u8 = HORIZ_DOWN | VERT_RIGHT_UP | VERT_RIGHT_DOWN;
pub const D_TT_WRONG_SEVEN_1: u8 = D_SEVEN | VERT_LEFT_DOWN | HORIZ_DOWN;
pub const D_TT_WRONG_SEVEN_2: u8 = D_SEVEN | HORIZ_DOWN;
pub const D_UNKNOWN: u8 = 0;

pub const NUMBER_OF_DIGITS: i32 = 6;
pub const DEC_H_RATIO: i32 = 5;
pub const DEC_W_RATIO: i32 = 2;
pub const ONE_RATIO: i32 = 3;
pub const MINUS_RATIO: i32 = 2;
pub const SPC_FAC: f64 = 1.4;
pub const NEED_PIXELS: i32 = 1;
pub const MIN_SEGMENT: i32 = 1;
pub const MIN_CHAR_W: i32 = 1;
pub const MIN_CHAR_H: i32 = 1;
pub const IGNORE_PIXELS: i32 = 0;

pub const DEBUG_IMAGE_NAME: &str = "testbild.png";

// Option flags
pub const ABSOLUTE_THRESHOLD: u32 = 1;
pub const DO_ITERATIVE_THRESHOLD: u32 = 1 << 1;
pub const VERBOSE: u32 = 1 << 2;
pub const USE_DEBUG_IMAGE: u32 = 1 << 3;
pub const PROCESS_ONLY: u32 = 1 << 4;
pub const PRINT_INFO: u32 = 1 << 5;
pub const ADJUST_GRAY: u32 = 1 << 6;
pub const DEBUG_OUTPUT: u32 = 1 << 7;
pub const ASCII_ART_SEGMENTS: u32 = 1 << 8;
pub const PRINT_AS_HEX: u32 = 1 << 9;
pub const OMIT_DECIMAL: u32 = 1 << 10;
pub const PRINT_SPACES: u32 = 1 << 11;
pub const SPC_USE_AVG_DST: u32 = 1 << 12;
pub const ADAPT_AFTER_CROP: u32 = 1 << 13;

pub const SSOCR_BLACK: u8 = 0;
pub const SSOCR_WHITE: u8 = 255;
pub const SSOCR_DEFAULT_FOREGROUND: u8 = SSOCR_BLACK;
pub const SSOCR_DEFAULT_BACKGROUND: u8 = SSOCR_WHITE;

pub const MAXRGB: f64 = 255.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FgBg {
    FG,
    BG,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LuminanceType {
    Rec601,
    Rec709,
    Linear,
    Minimum,
    Maximum,
    Red,
    Green,
    Blue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Charset {
    Full,
    Digits,
    Decimal,
    Hexadecimal,
    TTRobot,
}

#[derive(Debug, Clone, Default)]
pub struct DigitStruct {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub digit: u8,
    pub spaces: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct IntervalStruct {
    pub min: i32,
    pub max: i32,
}

pub struct ColorStruct {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
