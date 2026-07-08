//! Binary entry point for `ssocr-rs`.
//!
//! This module parses command-line arguments, executes image processing pipelines,
//! detects digit regions in the processed image, and decodes the seven-segment displays
//! using the configured character set.

use ssocr_rs::defines;
use ssocr_rs::charset::parse_charset;
use ssocr_rs::defines::{
    Charset, Config, LuminanceType, PROG, THRESHOLD, NEED_PIXELS, MIN_SEGMENT,
    MIN_CHAR_W, MIN_CHAR_H, IGNORE_PIXELS, NUMBER_OF_DIGITS, ONE_RATIO, MINUS_RATIO,
    DEC_H_RATIO, DEC_W_RATIO, SPC_FAC, SSOCR_DEFAULT_FOREGROUND, SSOCR_DEFAULT_BACKGROUND,
    DEBUG_IMAGE_NAME, SSOCR_BLACK, SSOCR_WHITE, Direction,
};
use ssocr_rs::help;
use ssocr_rs::imgproc::{
    adapt_threshold, closing, crop, dilation, dynamic_threshold, erosion,
    get_minmaxval, gray_stretch, grayscale, invert, keep_pixels_filter, make_mono,
    mirror, opening, remove_isolated, rotate, set_pixels_filter, shear, white_border,
};

use anyhow::Result;
use std::io::Read;


/// Parses a digit count range or a single digit count constraint.
///
/// Handles string representations such as `"-1"` (auto-detect), `"5"` (exactly 5 digits),
/// or `"4-6"` (between 4 and 6 digits).
///
/// # Arguments
/// * `s` - The range/number string.
///
/// # Returns
/// A tuple `(min, max)` of the parsed range, or `None` if parsing fails.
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
///
/// # Arguments
/// * `s` - The dimension string.
///
/// # Returns
/// A tuple `(width, height)` of the parsed dimensions, or `None` if parsing fails.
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
///
/// Handles all short/long options and command keywords.
///
/// # Arguments
/// * `args` - The command-line arguments list.
///
/// # Returns
/// A parsed [`Config`] on success, or an error.
fn parse_args(args: &[String]) -> Result<Config> {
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
                    help::print_help(PROG);
                    std::process::exit(42);
                }
                "-V" | "--version" => {
                    help::print_version();
                    std::process::exit(42);
                }
                "-v" | "--verbose" => {
                    config.flags |= defines::VERBOSE;
                }
                "-a" | "--absolute-threshold" => {
                    config.flags |= defines::ABSOLUTE_THRESHOLD;
                }
                "-T" | "--iter-threshold" => {
                    config.flags |= defines::DO_ITERATIVE_THRESHOLD;
                }
                "-P" | "--debug-output" => {
                    config.flags |= defines::VERBOSE | defines::DEBUG_OUTPUT;
                }
                "-p" | "--process-only" => {
                    config.flags |= defines::PROCESS_ONLY;
                }
                "-I" | "--print-info" => {
                    config.flags |= defines::PRINT_INFO;
                }
                "-g" | "--adjust-gray" => {
                    config.flags |= defines::ADJUST_GRAY;
                }
                "-S" | "--ascii-art-segments" => {
                    config.flags |= defines::ASCII_ART_SEGMENTS;
                }
                "-X" | "--print-as-hex" => {
                    config.flags |= defines::PRINT_AS_HEX;
                }
                "-C" | "--omit-decimal-point" => {
                    config.flags |= defines::OMIT_DECIMAL;
                }
                "-s" | "--print-spaces" => {
                    config.flags |= defines::PRINT_SPACES;
                }
                "-G" | "--space-average" => {
                    config.flags |= defines::SPC_USE_AVG_DST;
                }
                "-F" | "--adapt-after-crop" => {
                    config.flags |= defines::ADAPT_AFTER_CROP;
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
                    config.flags |= defines::USE_DEBUG_IMAGE;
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
                        help::print_lum_help();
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
                        help::print_cs_help();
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



/// The main entry point of the `ssocr-rs` CLI tool.
///
/// Parses options, loads the input image, runs the configured pipeline of
/// image processing commands, adapts the threshold, executes the OCR engine,
/// and prints the result to stdout.
fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        help::print_short_usage(PROG);
        std::process::exit(99);
    }

    let config = match parse_args(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{}: error: {}", PROG, e);
            help::print_short_usage(PROG);
            std::process::exit(99);
        }
    };

    let mut image = if config.image_file == "-" {
        if config.flags & defines::VERBOSE != 0 {
            eprintln!("reading image from standard input");
        }
        let mut buffer = Vec::new();
        std::io::stdin().read_to_end(&mut buffer)?;
        image::load_from_memory(&buffer)?.to_rgba8()
    } else {
        image::open(&config.image_file)?.to_rgba8()
    };

    if (config.flags & defines::DEBUG_OUTPUT != 0) || (config.flags & defines::PRINT_INFO != 0) {
        eprintln!("image width: {}\nimage height: {}", image.width(), image.height());
        let (min_val, max_val) = get_minmaxval(&image, config.lt);
        eprintln!(
            "{:.2} <= lum <= {:.2} (lum should be in [0,255])",
            min_val, max_val
        );
    }

    let mut thresh = config.thresh;
    let mut is_adapted = false;

    // Process pipeline commands
    if config.flags & defines::VERBOSE != 0 && !config.commands.is_empty() {
        eprint!("got commands");
        for cmd in &config.commands {
            eprint!(" {}", cmd);
        }
        eprintln!();
    }

    let mut cmd_idx = 0;
    while cmd_idx < config.commands.len() {
        let cmd = &config.commands[cmd_idx];
        if cmd.eq_ignore_ascii_case("dilation") {
            let mut n = 1;
            if cmd_idx + 1 < config.commands.len()
                && let Ok(val) = config.commands[cmd_idx + 1].parse::<i32>()
                    && val > 0 {
                        n = val;
                        cmd_idx += 1;
                    }
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = dilation(
                &image,
                thresh,
                config.lt,
                n,
                config.foreground,
                config.background,
            );
        } else if cmd.eq_ignore_ascii_case("erosion") {
            let mut n = 1;
            if cmd_idx + 1 < config.commands.len()
                && let Ok(val) = config.commands[cmd_idx + 1].parse::<i32>()
                    && val > 0 {
                        n = val;
                        cmd_idx += 1;
                    }
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = erosion(
                &image,
                thresh,
                config.lt,
                n,
                config.foreground,
                config.background,
            );
        } else if cmd.eq_ignore_ascii_case("opening") {
            let mut n = 1;
            if cmd_idx + 1 < config.commands.len()
                && let Ok(val) = config.commands[cmd_idx + 1].parse::<i32>()
                    && val > 0 {
                        n = val;
                        cmd_idx += 1;
                    }
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = opening(
                &image,
                thresh,
                config.lt,
                n,
                config.foreground,
                config.background,
            );
        } else if cmd.eq_ignore_ascii_case("closing") {
            let mut n = 1;
            if cmd_idx + 1 < config.commands.len()
                && let Ok(val) = config.commands[cmd_idx + 1].parse::<i32>()
                    && val > 0 {
                        n = val;
                        cmd_idx += 1;
                    }
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = closing(
                &image,
                thresh,
                config.lt,
                n,
                config.foreground,
                config.background,
            );
        } else if cmd.eq_ignore_ascii_case("remove_isolated") {
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = remove_isolated(
                &image,
                thresh,
                config.lt,
                config.foreground,
                config.background,
            );
        } else if cmd.eq_ignore_ascii_case("make_mono") {
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = make_mono(
                &image,
                thresh,
                config.lt,
                config.foreground,
                config.background,
            );
        } else if cmd.eq_ignore_ascii_case("white_border") {
            let mut w = 1;
            if cmd_idx + 1 < config.commands.len()
                && let Ok(val) = config.commands[cmd_idx + 1].parse::<i32>()
                    && val > 0 {
                        w = val;
                        cmd_idx += 1;
                    }
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = white_border(&image, w, config.background);
        } else if cmd.eq_ignore_ascii_case("shear") {
            if cmd_idx + 1 < config.commands.len() {
                let offset: i32 = config.commands[cmd_idx + 1].parse()?;
                cmd_idx += 1;
                thresh = adapt_threshold(
                    &image,
                    thresh,
                    config.lt,
                    config.flags,
                    false,
                    &mut is_adapted,
                );
                image = shear(&image, offset, config.background);
            } else {
                anyhow::bail!("shear command needs an argument");
            }
        } else if cmd.eq_ignore_ascii_case("set_pixels_filter") {
            if cmd_idx + 1 < config.commands.len() {
                let mask: i32 = config.commands[cmd_idx + 1].parse()?;
                cmd_idx += 1;
                thresh = adapt_threshold(
                    &image,
                    thresh,
                    config.lt,
                    config.flags,
                    false,
                    &mut is_adapted,
                );
                image = set_pixels_filter(
                    &image,
                    thresh,
                    config.lt,
                    mask,
                    config.foreground,
                    config.background,
                );
            } else {
                anyhow::bail!("set_pixels_filter command needs an argument");
            }
        } else if cmd.eq_ignore_ascii_case("keep_pixels_filter") {
            if cmd_idx + 1 < config.commands.len() {
                let mask: i32 = config.commands[cmd_idx + 1].parse()?;
                cmd_idx += 1;
                thresh = adapt_threshold(
                    &image,
                    thresh,
                    config.lt,
                    config.flags,
                    false,
                    &mut is_adapted,
                );
                image = keep_pixels_filter(
                    &image,
                    thresh,
                    config.lt,
                    mask,
                    config.foreground,
                    config.background,
                );
            } else {
                anyhow::bail!("keep_pixels_filter command needs an argument");
            }
        } else if cmd.eq_ignore_ascii_case("dynamic_threshold") {
            if cmd_idx + 2 < config.commands.len() {
                let ww: i32 = config.commands[cmd_idx + 1].parse()?;
                let wh: i32 = config.commands[cmd_idx + 2].parse()?;
                cmd_idx += 2;
                thresh = adapt_threshold(
                    &image,
                    thresh,
                    config.lt,
                    config.flags,
                    false,
                    &mut is_adapted,
                );
                image = dynamic_threshold(
                    &image,
                    thresh,
                    config.lt,
                    ww,
                    wh,
                    config.foreground,
                    config.background,
                );
            } else {
                anyhow::bail!("dynamic_threshold command needs two arguments");
            }
        } else if cmd.eq_ignore_ascii_case("rgb_threshold") {
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = make_mono(
                &image,
                thresh,
                LuminanceType::Minimum,
                config.foreground,
                config.background,
            );
        } else if cmd.eq_ignore_ascii_case("r_threshold") {
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = make_mono(
                &image,
                thresh,
                LuminanceType::Red,
                config.foreground,
                config.background,
            );
        } else if cmd.eq_ignore_ascii_case("g_threshold") {
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = make_mono(
                &image,
                thresh,
                LuminanceType::Green,
                config.foreground,
                config.background,
            );
        } else if cmd.eq_ignore_ascii_case("b_threshold") {
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = make_mono(
                &image,
                thresh,
                LuminanceType::Blue,
                config.foreground,
                config.background,
            );
        } else if cmd.eq_ignore_ascii_case("invert") {
            thresh = adapt_threshold(
                &image,
                thresh,
                config.lt,
                config.flags,
                false,
                &mut is_adapted,
            );
            image = invert(
                &image,
                thresh,
                config.lt,
                config.foreground,
                config.background,
            );
        } else if cmd.eq_ignore_ascii_case("gray_stretch") {
            if cmd_idx + 2 < config.commands.len() {
                let mut t1: f64 = config.commands[cmd_idx + 1].parse()?;
                let mut t2: f64 = config.commands[cmd_idx + 2].parse()?;
                cmd_idx += 2;
                if config.flags & defines::ADJUST_GRAY != 0 {
                    if config.flags & defines::VERBOSE != 0 {
                        eprintln!(" adjusting T1={:.2} and T2={:.2} to image", t1, t2);
                    }
                    let (min_val, max_val) = get_minmaxval(&image, config.lt);
                    t1 = min_val + t1 / 100.0 * (max_val - min_val);
                    t2 = min_val + t2 / 100.0 * (max_val - min_val);
                    if config.flags & defines::VERBOSE != 0 {
                        eprintln!(" adjusted to T1={:.2} and T2={:.2}", t1, t2);
                    }
                }
                thresh = adapt_threshold(
                    &image,
                    thresh,
                    config.lt,
                    config.flags,
                    false,
                    &mut is_adapted,
                );
                image = gray_stretch(&image, t1, t2, config.lt);
            } else {
                anyhow::bail!("gray_stretch command needs two arguments");
            }
        } else if cmd.eq_ignore_ascii_case("grayscale") {
            image = grayscale(&image, config.lt);
        } else if cmd.eq_ignore_ascii_case("crop") {
            if cmd_idx + 4 < config.commands.len() {
                let x: i32 = config.commands[cmd_idx + 1].parse()?;
                let y: i32 = config.commands[cmd_idx + 2].parse()?;
                let cw: i32 = config.commands[cmd_idx + 3].parse()?;
                let ch: i32 = config.commands[cmd_idx + 4].parse()?;
                cmd_idx += 4;
                if config.flags & defines::ADAPT_AFTER_CROP == 0 {
                    thresh = adapt_threshold(
                        &image,
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                }
                image = crop(&image, x, y, cw, ch);
                if (config.flags & defines::DEBUG_OUTPUT != 0)
                    || (config.flags & defines::VERBOSE != 0)
                {
                    eprintln!(
                        "  cropped image width: {}\n  cropped image height: {}",
                        image.width(),
                        image.height()
                    );
                }
                if (config.flags & defines::DEBUG_OUTPUT != 0)
                    || (config.flags & defines::PRINT_INFO != 0)
                    || (config.flags & defines::VERBOSE != 0)
                {
                    let (min_val, max_val) = get_minmaxval(&image, config.lt);
                    eprintln!(
                        "  {:.2} <= lum <= {:.2} in cropped image (lum should be in [0,255])",
                        min_val, max_val
                    );
                }
                thresh = adapt_threshold(
                    &image,
                    thresh,
                    config.lt,
                    config.flags,
                    true,
                    &mut is_adapted,
                );
            } else {
                anyhow::bail!("crop command needs 4 arguments");
            }
        } else if cmd.eq_ignore_ascii_case("rotate") {
            if cmd_idx + 1 < config.commands.len() {
                let theta: f64 = config.commands[cmd_idx + 1].parse()?;
                cmd_idx += 1;
                thresh = adapt_threshold(
                    &image,
                    thresh,
                    config.lt,
                    config.flags,
                    false,
                    &mut is_adapted,
                );
                image = rotate(&image, theta, config.background);
            } else {
                anyhow::bail!("rotate command needs an argument");
            }
        } else if cmd.eq_ignore_ascii_case("mirror") {
            if cmd_idx + 1 < config.commands.len() {
                let dir_str = &config.commands[cmd_idx + 1];
                cmd_idx += 1;
                let dir = if dir_str.starts_with("horiz") {
                    Direction::Horizontal
                } else if dir_str.starts_with("vert") {
                    Direction::Vertical
                } else {
                    anyhow::bail!("argument to 'mirror' must be 'horiz' or 'vert'");
                };
                image = mirror(&image, dir);
            } else {
                anyhow::bail!("mirror command needs argument 'horiz' or 'vert'");
            }
        } else {
            anyhow::bail!("unknown command \"{}\"", cmd);
        }
        cmd_idx += 1;
    }

    // Output image if requested
    if let Some(ref out_file) = config.output_file {
        image.save(out_file)?;
    }

    if config.flags & defines::PROCESS_ONLY != 0 {
        std::process::exit(3);
    }

    thresh = adapt_threshold(
        &image,
        thresh,
        config.lt,
        config.flags,
        false,
        &mut is_adapted,
    );

    // Call the OCR engine directly from the library
    match ssocr_rs::ocr::run_ocr(&image, thresh, &config) {
        Ok(ocr_result) => {
            println!("{}", ocr_result);
            if ocr_result.contains('_') {
                std::process::exit(2);
            } else {
                std::process::exit(0);
            }
        }
        Err(e) => {
            eprintln!("{}: error: {}", PROG, e);
            std::process::exit(1);
        }
    }
}
