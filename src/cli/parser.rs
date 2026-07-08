//! Command-line argument parsing and configuration builders.

use crate::constants::{
    self, Charset, Config, LuminanceType,
    DEC_H_RATIO, DEC_W_RATIO, IGNORE_PIXELS, MINUS_RATIO, MIN_CHAR_H, MIN_CHAR_W,
    MIN_SEGMENT, NEED_PIXELS, NUMBER_OF_DIGITS, ONE_RATIO, PROG, SPC_FAC,
    SSOCR_DEFAULT_BACKGROUND, SSOCR_DEFAULT_FOREGROUND, THRESHOLD,
    DEBUG_IMAGE_NAME, SSOCR_BLACK, SSOCR_WHITE, parse_charset,
};
use crate::cli::printer::{print_help, print_version, print_lum_help, print_cs_help};
use anyhow::Result;

/// Handles string representations such as `"-1"` (auto-detect), `"5"` (exactly 5 digits),
/// or `"4-6"` (between 4 and 6 digits).
fn parse_interval(s: &str) -> Option<(i32, i32)> {
    if s == "-1" {
        return Some((-1, -1));
    }
    if let Some(pos) = s.find('-') {
        let left = &s[..pos];
        let right = &s[pos + 1..];
        if left.is_empty() || right.is_empty() {
            return None;
        }
        let min_val = left.parse::<i32>().ok()?;
        let max_val = right.parse::<i32>().ok()?;
        if min_val < 1 || max_val < min_val {
            return None;
        }
        Some((min_val, max_val))
    } else {
        let val = s.parse::<i32>().ok()?;
        if val < 1 {
            return None;
        }
        Some((val, val))
    }
}

/// Parses a dimension string in the format `WxH` (e.g. `20x40`).
fn parse_dimensions(s: &str) -> Option<(i32, i32)> {
    let parts: Vec<&str> = s.split('x').collect();
    if parts.len() != 2 {
        return None;
    }
    let w = parts[0].parse::<i32>().ok()?;
    let h = parts[1].parse::<i32>().ok()?;
    if w < 1 || h < 1 {
        return None;
    }
    Some((w, h))
}

/// Parses the command-line arguments into a consolidated [`Config`] structure.
pub fn parse_args(args: &[String]) -> Result<Config> {
    let mut config = Config {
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
    };

    let mut i = 1;
    let mut positional = Vec::new();

    while i < args.len() {
        let arg = &args[i];
        if arg.starts_with('-') && arg != "-" {
            let mut opt_name = arg.clone();
            let mut opt_val: Option<String> = None;

            if arg.starts_with("--") {
                if let Some(pos) = arg.find('=') {
                    opt_name = arg[..pos].to_string();
                    opt_val = Some(arg[pos + 1..].to_string());
                }
            } else {
                if arg.len() > 2 {
                    let char_opt = &arg[1..2];
                    if "tnNMiidrmoOfblcHWAD".contains(char_opt) {
                        opt_name = format!("-{}", char_opt);
                        opt_val = Some(arg[2..].to_string());
                    }
                }
            }

            match opt_name.as_str() {
                "-h" | "--help" => {
                    print_help(PROG);
                    std::process::exit(42);
                }
                "-V" | "--version" => {
                    print_version();
                    std::process::exit(42);
                }
                "-v" | "--verbose" => {
                    config.flags |= constants::VERBOSE;
                }
                "-a" | "--absolute-threshold" => {
                    config.flags |= constants::ABSOLUTE_THRESHOLD;
                }
                "-T" | "--iter-threshold" => {
                    config.flags |= constants::DO_ITERATIVE_THRESHOLD;
                }
                "-P" | "--debug-output" => {
                    config.flags |= constants::VERBOSE | constants::DEBUG_OUTPUT;
                }
                "-p" | "--process-only" => {
                    config.flags |= constants::PROCESS_ONLY;
                }
                "-I" | "--print-info" => {
                    config.flags |= constants::PRINT_INFO;
                }
                "-g" | "--adjust-gray" => {
                    config.flags |= constants::ADJUST_GRAY;
                }
                "-S" | "--ascii-art-segments" => {
                    config.flags |= constants::ASCII_ART_SEGMENTS;
                }
                "-X" | "--print-as-hex" => {
                    config.flags |= constants::PRINT_AS_HEX;
                }
                "-C" | "--omit-decimal-point" => {
                    config.flags |= constants::OMIT_DECIMAL;
                }
                "-s" | "--print-spaces" => {
                    config.flags |= constants::PRINT_SPACES;
                }
                "-G" | "--space-average" => {
                    config.flags |= constants::SPC_USE_AVG_DST;
                }
                "-F" | "--adapt-after-crop" => {
                    config.flags |= constants::ADAPT_AFTER_CROP;
                }
                "-t" | "--threshold" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if let Ok(v) = val.parse::<f64>()
                        && (0.0..=100.0).contains(&v) {
                            config.thresh = v;
                        }
                }
                "-n" | "--number-pixels" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if let Ok(v) = val.parse::<i32>()
                        && v >= 1 {
                            config.need_pixels = v;
                        }
                }
                "-N" | "--min-segment" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if let Ok(v) = val.parse::<i32>()
                        && v >= 1 {
                            config.min_segment = v;
                            config.need_pixels = v;
                        }
                }
                "-i" | "--ignore-pixels" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if let Ok(v) = val.parse::<i32>()
                        && v >= 0 {
                            config.ignore_pixels = v;
                        }
                }
                "-M" | "--min-char-dims" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if let Some((w, h)) = parse_dimensions(&val) {
                        config.min_char_w = w;
                        config.min_char_h = h;
                    }
                }
                "-d" | "--number-digits" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if let Some((min_d, max_d)) = parse_interval(&val) {
                        config.expected_digits_min = min_d;
                        config.expected_digits_max = max_d;
                    }
                }
                "-r" | "--one-ratio" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if let Ok(v) = val.parse::<i32>()
                        && v >= 2 {
                            config.one_ratio = v;
                        }
                }
                "-m" | "--minus-ratio" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if let Ok(v) = val.parse::<i32>()
                        && v >= 1 {
                            config.minus_ratio = v;
                        }
                }
                "-H" | "--dec-h-ratio" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if let Ok(v) = val.parse::<i32>()
                        && v >= 2 {
                            config.dec_h_ratio = v;
                        }
                }
                "-W" | "--dec-w-ratio" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if let Ok(v) = val.parse::<i32>()
                        && v >= 1 {
                            config.dec_w_ratio = v;
                        }
                }
                "-A" | "--space-factor" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if let Ok(v) = val.parse::<f64>()
                        && v >= 1.0 {
                            config.spc_fac = v;
                        }
                }
                "-o" | "--output-image" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    config.output_file = Some(val);
                }
                "-O" | "--output-format" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    config.output_fmt = Some(val);
                }
                "-D" | "--debug-image" => {
                    config.flags |= constants::USE_DEBUG_IMAGE;
                    if let Some(v) = opt_val {
                        config.debug_image_file = Some(v);
                    } else {
                        config.debug_image_file = Some(DEBUG_IMAGE_NAME.to_string());
                    }
                }
                "-f" | "--foreground" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if val.to_lowercase() == "black" {
                        config.foreground = SSOCR_BLACK;
                        config.background = SSOCR_WHITE;
                    } else if val.to_lowercase() == "white" {
                        config.foreground = SSOCR_WHITE;
                        config.background = SSOCR_BLACK;
                    } else {
                        anyhow::bail!("foreground color must be black or white");
                    }
                }
                "-b" | "--background" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if val.to_lowercase() == "black" {
                        config.background = SSOCR_BLACK;
                        config.foreground = SSOCR_WHITE;
                    } else if val.to_lowercase() == "white" {
                        config.background = SSOCR_WHITE;
                        config.foreground = SSOCR_BLACK;
                    } else {
                        anyhow::bail!("background color must be black or white");
                    }
                }
                "-l" | "--luminance" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if val.to_lowercase() == "help" {
                        print_lum_help();
                        std::process::exit(42);
                    }
                    config.lt = match val.to_lowercase().as_str() {
                        "rec601" => LuminanceType::Rec601,
                        "rec709" => LuminanceType::Rec709,
                        "linear" => LuminanceType::Linear,
                        "minimum" => LuminanceType::Minimum,
                        "maximum" => LuminanceType::Maximum,
                        "red" => LuminanceType::Red,
                        "green" => LuminanceType::Green,
                        "blue" => LuminanceType::Blue,
                        _ => anyhow::bail!("unknown luminance formula {}", val),
                    };
                }
                "-c" | "--charset" => {
                    let val = match opt_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            args[i].clone()
                        }
                    };
                    if val.to_lowercase() == "help" {
                        print_cs_help();
                        std::process::exit(42);
                    }
                    if let Some(cs) = parse_charset(&val) {
                        config.charset = cs;
                    } else {
                        anyhow::bail!("unknown charset {}", val);
                    }
                }
                _ => {
                    anyhow::bail!("unknown option {}", arg);
                }
            }
        } else {
            positional.push(arg.clone());
        }
        i += 1;
    }

    if positional.is_empty() {
        anyhow::bail!("no image filename given");
    }

    config.image_file = positional.pop().unwrap();
    config.commands = positional;

    Ok(config)
}
