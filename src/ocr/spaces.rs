//! White space detection and gap analysis between adjacent digits.

use crate::constants::{Config, DigitStruct};

/// Checks distances between adjacent digits and inserts spaces into DigitStruct if the distance exceeds thresholds.
pub fn check_digit_spacing(config: &Config, digits: &mut [DigitStruct]) {
    if (config.flags & crate::constants::PRINT_SPACES != 0) && digits.len() > 2 {
        if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
            eprintln!("looking for white space");
        }

        let mut min_dst = digits[1].x2 - digits[0].x2;
        let mut dst_sum = min_dst;

        if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
            eprintln!(" distance between digits 0 and 1 is {}", min_dst);
        }

        for i in 2..digits.len() {
            let cur_dst = digits[i].x2 - digits[i - 1].x2;
            if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                eprintln!(
                    " distance between digits {} and {} is {}",
                    i - 1,
                    i,
                    cur_dst
                );
            }
            if cur_dst < min_dst {
                min_dst = cur_dst;
            }
            dst_sum += cur_dst;
        }

        let avg_dst = dst_sum / (digits.len() - 1) as i32;
        let base_dst = if config.flags & crate::constants::SPC_USE_AVG_DST != 0 {
            avg_dst
        } else {
            min_dst
        };
        let base_dst = base_dst.max(1);

        if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
            eprintln!(" minimum digit distance: {}", min_dst);
            eprintln!(" average digit distance: {}", avg_dst);
            eprintln!(
                " adding spaces for distance greater than: {}",
                (config.spc_fac * base_dst as f64) as i32
            );
        }

        for i in 0..(digits.len() - 1) {
            let num_spc = ((digits[i + 1].x2 - digits[i].x2) as f64
                / (config.spc_fac * base_dst as f64)) as i32;
            if num_spc > 0 {
                if config.flags & crate::constants::DEBUG_OUTPUT != 0 {
                    eprintln!(" adding {} space character(s) after digit {}", num_spc, i);
                }
                digits[i].spaces = num_spc;
            }
        }
    }
}
