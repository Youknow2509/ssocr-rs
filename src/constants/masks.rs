#![allow(non_upper_case_globals)]

//! Bitmask layout definitions and search states for seven-segment displays.

/// The program name.
pub const PROG: &str = "ssocr-rs";
/// The program version.
pub const VERSION: &str = "2.25.1-rs";

/// The default threshold value (in percent) to distinguish black from white.
pub const THRESHOLD: f64 = 50.0;

// States
/// Search state: finding a dark region.
pub const FIND_DARK: i32 = 0;
/// Search state: finding a light region.
pub const FIND_LIGHT: i32 = 1;

/// Constant representing a dark pixel/region.
pub const DARK: i32 = 0;
/// Constant representing a light pixel/region.
pub const LIGHT: i32 = 1;
/// Constant representing an unknown pixel/region state.
pub const UNKNOWN: i32 = 2;

// Segments
/// Bitmask for the upper horizontal segment (A).
pub const HORIZ_UP: u8 = 1;
/// Bitmask for the upper-left vertical segment (F).
pub const VERT_LEFT_UP: u8 = 2;
/// Bitmask for the upper-right vertical segment (B).
pub const VERT_RIGHT_UP: u8 = 4;
/// Bitmask for the middle horizontal segment (G).
pub const HORIZ_MID: u8 = 8;
/// Bitmask for the lower-left vertical segment (E).
pub const VERT_LEFT_DOWN: u8 = 16;
/// Bitmask for the lower-right vertical segment (C).
pub const VERT_RIGHT_DOWN: u8 = 32;
/// Bitmask for the lower horizontal segment (D).
pub const HORIZ_DOWN: u8 = 64;
/// Bitmask containing all active segments (A, B, C, D, E, F, G).
pub const ALL_SEGS: u8 = 127;
/// Bitmask representing the decimal point segment.
pub const DECIMAL: u8 = 128;
/// Bitmask representing a minus sign (same as middle segment).
pub const MINUS: u8 = HORIZ_MID;

/// Maximum value for character lookup table.
pub const CHARSET_MAX: usize = 128;

// Digits bitmasks
/// Bitmask representing digit '0' (all segments except middle horizontal).
pub const D_ZERO: u8 = ALL_SEGS & !HORIZ_MID;
/// Bitmask representing digit '1' (right vertical segments).
pub const D_ONE: u8 = VERT_RIGHT_UP | VERT_RIGHT_DOWN;
/// Bitmask representing digit '2'.
pub const D_TWO: u8 = ALL_SEGS & !(VERT_LEFT_UP | VERT_RIGHT_DOWN);
/// Bitmask representing digit '3'.
pub const D_THREE: u8 = ALL_SEGS & !(VERT_LEFT_UP | VERT_LEFT_DOWN);
/// Bitmask representing digit '4'.
pub const D_FOUR: u8 = ALL_SEGS & !(HORIZ_UP | VERT_LEFT_DOWN | HORIZ_DOWN);
/// Bitmask representing digit '5'.
pub const D_FIVE: u8 = ALL_SEGS & !(VERT_RIGHT_UP | VERT_LEFT_DOWN);
/// Bitmask representing digit '6'.
pub const D_SIX: u8 = ALL_SEGS & !VERT_RIGHT_UP;
/// Bitmask representing digit '7'.
pub const D_SEVEN: u8 = HORIZ_UP | VERT_RIGHT_UP | VERT_RIGHT_DOWN;
/// Alternate bitmask representing digit '7' with vertical left up segment.
pub const D_ALTSEVEN: u8 = VERT_LEFT_UP | D_SEVEN;
/// Bitmask representing digit '8' (all segments active).
pub const D_EIGHT: u8 = ALL_SEGS;
/// Bitmask representing digit '9' (all segments except lower-left vertical).
pub const D_NINE: u8 = ALL_SEGS & !VERT_LEFT_DOWN;
/// Alternate bitmask representing digit '9' without lower-left vertical and lower horizontal.
pub const D_ALTNINE: u8 = ALL_SEGS & !(VERT_LEFT_DOWN | HORIZ_DOWN);
/// Bitmask representing decimal point.
pub const D_DECIMAL: u8 = DECIMAL;
/// Bitmask representing a minus sign.
pub const D_MINUS: u8 = MINUS;
/// Bitmask representing hexadecimal letter 'a/A'.
pub const D_HEX_A: u8 = ALL_SEGS & !HORIZ_DOWN;
/// Bitmask representing hexadecimal letter 'b'.
pub const D_HEX_b: u8 = ALL_SEGS & !(HORIZ_UP | VERT_RIGHT_UP);
/// Bitmask representing hexadecimal letter 'C'.
pub const D_HEX_C: u8 = ALL_SEGS & !(VERT_RIGHT_UP | HORIZ_MID | VERT_RIGHT_DOWN);
/// Bitmask representing hexadecimal letter 'c'.
pub const D_HEX_c: u8 = HORIZ_MID | VERT_LEFT_DOWN | HORIZ_DOWN;
/// Bitmask representing hexadecimal letter 'd'.
pub const D_HEX_d: u8 = ALL_SEGS & !(HORIZ_UP | VERT_LEFT_UP);
/// Bitmask representing hexadecimal letter 'E'.
pub const D_HEX_E: u8 = ALL_SEGS & !(VERT_RIGHT_UP | VERT_RIGHT_DOWN);
/// Bitmask representing hexadecimal letter 'F'.
pub const D_HEX_F: u8 = ALL_SEGS & !(VERT_RIGHT_UP | VERT_RIGHT_DOWN | HORIZ_DOWN);
/// Bitmask representing letter 'U'.
pub const D_U: u8 = D_ZERO & !HORIZ_UP;
/// Bitmask representing letter 'T'.
pub const D_T: u8 = ALL_SEGS & !(HORIZ_UP | VERT_RIGHT_UP | VERT_RIGHT_DOWN);
/// Bitmask representing letter 'L'.
pub const D_L: u8 = D_T & !HORIZ_MID;
/// Bitmask representing letter 'H'.
pub const D_H: u8 = ALL_SEGS & !(HORIZ_UP | HORIZ_DOWN);
/// Bitmask representing letter 'h'.
pub const D_h: u8 = VERT_LEFT_UP | VERT_LEFT_DOWN | HORIZ_MID | VERT_RIGHT_DOWN;
/// Bitmask representing letter 'R'.
pub const D_R: u8 = D_ZERO & !(VERT_RIGHT_DOWN | HORIZ_DOWN);
/// Alternate bitmask representing letter 'R'.
pub const D_ALT_R: u8 = VERT_LEFT_UP | VERT_LEFT_DOWN | HORIZ_UP;
/// Bitmask representing letter 'r'.
pub const D_r: u8 = VERT_LEFT_DOWN | HORIZ_MID;
/// Bitmask representing letter 'P'.
pub const D_P: u8 = D_HEX_F | VERT_RIGHT_UP;
/// Bitmask representing letter 'N'.
pub const D_N: u8 = D_ZERO & !HORIZ_DOWN;
/// Bitmask representing letter 'n'.
pub const D_n: u8 = VERT_LEFT_DOWN | VERT_RIGHT_DOWN | HORIZ_MID;
/// Bitmask representing letter 'Y'.
pub const D_Y: u8 = ALL_SEGS & !(HORIZ_UP | VERT_LEFT_DOWN);
/// Bitmask representing letter 'J'.
pub const D_J: u8 = HORIZ_DOWN | VERT_RIGHT_UP | VERT_RIGHT_DOWN;
/// Alternate bitmask representing a malformed or custom '7' (used by TTRobot).
pub const D_TT_WRONG_SEVEN_1: u8 = D_SEVEN | VERT_LEFT_DOWN | HORIZ_DOWN;
/// Alternate bitmask representing another malformed or custom '7' (used by TTRobot).
pub const D_TT_WRONG_SEVEN_2: u8 = D_SEVEN | HORIZ_DOWN;
/// Bitmask representing an unknown character state (no segments active).
pub const D_UNKNOWN: u8 = 0;
