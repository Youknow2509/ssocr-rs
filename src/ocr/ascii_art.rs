//! ASCII Art visualization for recognized seven-segment displays.

use crate::constants::{DigitStruct, HORIZ_UP, VERT_LEFT_UP, HORIZ_MID, D_MINUS, VERT_RIGHT_UP, VERT_LEFT_DOWN, HORIZ_DOWN, D_DECIMAL, VERT_RIGHT_DOWN};

fn eprint_spaces(n: i32) {
    for _ in 0..n {
        eprint!(" ");
    }
}

/// Prints a list of DigitStruct elements as an ASCII-art representation of the displays.
pub fn print_ascii_art_segments(digits: &[DigitStruct]) {
    eprintln!("Display as seen by ssocr:");
    // top row
    for digit in digits {
        eprint!("  ");
        if digit.digit & HORIZ_UP != 0 {
            eprint!("_");
        } else {
            eprint!(" ");
        }
        eprint!(" ");
        eprint_spaces(digit.spaces * 3);
    }
    eprintln!();
    // middle row
    for digit in digits {
        eprint!(" ");
        if digit.digit & VERT_LEFT_UP != 0 {
            eprint!("|");
        } else {
            eprint!(" ");
        }
        if digit.digit & HORIZ_MID != 0 || digit.digit == D_MINUS {
            eprint!("_");
        } else {
            eprint!(" ");
        }
        if digit.digit & VERT_RIGHT_UP != 0 {
            eprint!("|");
        } else {
            eprint!(" ");
        }
        eprint_spaces(digit.spaces * 3);
    }
    eprintln!();
    // bottom row
    for digit in digits {
        eprint!(" ");
        if digit.digit & VERT_LEFT_DOWN != 0 {
            eprint!("|");
        } else {
            eprint!(" ");
        }
        if digit.digit & HORIZ_DOWN != 0 {
            eprint!("_");
        } else if digit.digit == D_DECIMAL {
            eprint!(".");
        } else {
            eprint!(" ");
        }
        if digit.digit & VERT_RIGHT_DOWN != 0 {
            eprint!("|");
        } else {
            eprint!(" ");
        }
        eprint_spaces(digit.spaces * 3);
    }
    eprintln!("\n");
}
