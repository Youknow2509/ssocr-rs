//! Compile-time character set lookup tables.

use crate::constants::masks::*;
use crate::constants::config::Charset;

// Compile-time static evaluation of character set tables
const CHARSET_FULL: [char; CHARSET_MAX + 1] = {
    let mut arr = ['_'; CHARSET_MAX + 1];
    arr[D_ZERO as usize] = '0';
    arr[D_ONE as usize] = '1';
    arr[D_TWO as usize] = '2';
    arr[D_THREE as usize] = '3';
    arr[D_FOUR as usize] = '4';
    arr[D_FIVE as usize] = '5';
    arr[D_SIX as usize] = '6';
    arr[D_SEVEN as usize] = '7';
    arr[D_ALTSEVEN as usize] = '7';
    arr[D_EIGHT as usize] = '8';
    arr[D_NINE as usize] = '9';
    arr[D_ALTNINE as usize] = '9';
    arr[D_DECIMAL as usize] = '.';
    arr[D_MINUS as usize] = '-';
    arr[D_HEX_A as usize] = 'a';
    arr[D_HEX_b as usize] = 'b';
    arr[D_HEX_C as usize] = 'c';
    arr[D_HEX_c as usize] = 'c';
    arr[D_HEX_d as usize] = 'd';
    arr[D_HEX_E as usize] = 'e';
    arr[D_HEX_F as usize] = 'f';
    arr[D_U as usize] = 'u';
    arr[D_T as usize] = 't';
    arr[D_L as usize] = 'l';
    arr[D_H as usize] = 'h';
    arr[D_h as usize] = 'h';
    arr[D_R as usize] = 'r';
    arr[D_ALT_R as usize] = 'r';
    arr[D_r as usize] = 'r';
    arr[D_P as usize] = 'p';
    arr[D_N as usize] = 'n';
    arr[D_n as usize] = 'n';
    arr[D_Y as usize] = 'y';
    arr[D_J as usize] = 'j';
    arr
};

const CHARSET_DIGITS: [char; CHARSET_MAX + 1] = {
    let mut arr = ['_'; CHARSET_MAX + 1];
    arr[D_ZERO as usize] = '0';
    arr[D_ONE as usize] = '1';
    arr[D_TWO as usize] = '2';
    arr[D_THREE as usize] = '3';
    arr[D_FOUR as usize] = '4';
    arr[D_FIVE as usize] = '5';
    arr[D_SIX as usize] = '6';
    arr[D_HEX_b as usize] = '6';
    arr[D_SEVEN as usize] = '7';
    arr[D_ALTSEVEN as usize] = '7';
    arr[D_EIGHT as usize] = '8';
    arr[D_NINE as usize] = '9';
    arr[D_ALTNINE as usize] = '9';
    arr
};

const CHARSET_DECIMAL: [char; CHARSET_MAX + 1] = {
    let mut arr = ['_'; CHARSET_MAX + 1];
    arr[D_ZERO as usize] = '0';
    arr[D_ONE as usize] = '1';
    arr[D_TWO as usize] = '2';
    arr[D_THREE as usize] = '3';
    arr[D_FOUR as usize] = '4';
    arr[D_FIVE as usize] = '5';
    arr[D_SIX as usize] = '6';
    arr[D_HEX_b as usize] = '6';
    arr[D_SEVEN as usize] = '7';
    arr[D_ALTSEVEN as usize] = '7';
    arr[D_EIGHT as usize] = '8';
    arr[D_NINE as usize] = '9';
    arr[D_ALTNINE as usize] = '9';
    arr[D_DECIMAL as usize] = '.';
    arr[D_MINUS as usize] = '-';
    arr
};

const CHARSET_HEXADECIMAL: [char; CHARSET_MAX + 1] = {
    let mut arr = ['_'; CHARSET_MAX + 1];
    arr[D_ZERO as usize] = '0';
    arr[D_ONE as usize] = '1';
    arr[D_TWO as usize] = '2';
    arr[D_THREE as usize] = '3';
    arr[D_FOUR as usize] = '4';
    arr[D_FIVE as usize] = '5';
    arr[D_SIX as usize] = '6';
    arr[D_SEVEN as usize] = '7';
    arr[D_ALTSEVEN as usize] = '7';
    arr[D_EIGHT as usize] = '8';
    arr[D_NINE as usize] = '9';
    arr[D_ALTNINE as usize] = '9';
    arr[D_DECIMAL as usize] = '.';
    arr[D_MINUS as usize] = '-';
    arr[D_HEX_A as usize] = 'a';
    arr[D_HEX_b as usize] = 'b';
    arr[D_HEX_C as usize] = 'c';
    arr[D_HEX_c as usize] = 'c';
    arr[D_HEX_d as usize] = 'd';
    arr[D_HEX_E as usize] = 'e';
    arr[D_HEX_F as usize] = 'f';
    arr
};

const CHARSET_TT_ROBOT: [char; CHARSET_MAX + 1] = {
    let mut arr = ['_'; CHARSET_MAX + 1];
    arr[D_ZERO as usize] = '0';
    arr[D_ONE as usize] = '1';
    arr[D_TWO as usize] = '2';
    arr[D_THREE as usize] = '3';
    arr[D_FOUR as usize] = '4';
    arr[D_FIVE as usize] = '5';
    arr[D_SIX as usize] = '6';
    arr[D_SEVEN as usize] = '7';
    arr[D_TT_WRONG_SEVEN_1 as usize] = '7';
    arr[D_TT_WRONG_SEVEN_2 as usize] = '7';
    arr[D_EIGHT as usize] = '8';
    arr[D_NINE as usize] = '9';
    arr[D_MINUS as usize] = '-';
    arr[D_HEX_A as usize] = 'a';
    arr[D_HEX_b as usize] = 'b';
    arr[D_HEX_C as usize] = 'c';
    arr[D_HEX_d as usize] = 'd';
    arr[D_U as usize] = 'v';
    arr[D_T as usize] = 't';
    arr[D_L as usize] = 'l';
    arr[D_H as usize] = 'h';
    arr[D_R as usize] = 'r';
    arr[D_P as usize] = 'p';
    arr[D_N as usize] = 'n';
    arr
};

/// Initializes and returns a lookup table mapping segment bitmasks to character representations.
pub const fn init_charset(cs: Charset) -> [char; CHARSET_MAX + 1] {
    match cs {
        Charset::Full => CHARSET_FULL,
        Charset::Digits => CHARSET_DIGITS,
        Charset::Decimal => CHARSET_DECIMAL,
        Charset::Hexadecimal => CHARSET_HEXADECIMAL,
        Charset::TTRobot => CHARSET_TT_ROBOT,
    }
}

/// Parses a string keyword into a corresponding [`Charset`] variant.
pub fn parse_charset(keyword: &str) -> Option<Charset> {
    let kw = keyword.to_lowercase();
    if kw.starts_with("full") {
        Some(Charset::Full)
    } else if kw.starts_with("digits") {
        Some(Charset::Digits)
    } else if kw.starts_with("decimal") {
        Some(Charset::Decimal)
    } else if kw.starts_with("hex") {
        Some(Charset::Hexadecimal)
    } else if kw.starts_with("tt_robot") {
        Some(Charset::TTRobot)
    } else {
        None
    }
}
