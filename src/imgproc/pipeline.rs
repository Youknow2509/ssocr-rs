//! Image processing command pipeline execution.

use crate::constants::{Config, Direction, LuminanceType, ADJUST_GRAY, VERBOSE, ADAPT_AFTER_CROP, DEBUG_OUTPUT, PRINT_INFO};
use crate::imgproc::{Thresholdable, Morphology, Transformable, Pipeline};
use anyhow::Result;
use image::RgbaImage;

impl Pipeline for RgbaImage {
    fn run_pipeline(&self, config: &Config) -> Result<(RgbaImage, f64)> {
        let mut image = self.clone();
        let mut thresh = config.thresh;
        let mut is_adapted = false;

        let mut cmd_idx = 0;
        while cmd_idx < config.commands.len() {
            let cmd = &config.commands[cmd_idx];
            match cmd.to_lowercase().as_str() {
                "dilation" => {
                    let mut n = 1;
                    if cmd_idx + 1 < config.commands.len()
                        && let Ok(val) = config.commands[cmd_idx + 1].parse::<i32>()
                            && val > 0 {
                                n = val;
                                cmd_idx += 1;
                            }
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.dilation(
                        thresh,
                        config.lt,
                        n,
                        config.foreground,
                        config.background,
                    );
                }
                "erosion" => {
                    let mut n = 1;
                    if cmd_idx + 1 < config.commands.len()
                        && let Ok(val) = config.commands[cmd_idx + 1].parse::<i32>()
                            && val > 0 {
                                n = val;
                                cmd_idx += 1;
                            }
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.erosion(
                        thresh,
                        config.lt,
                        n,
                        config.foreground,
                        config.background,
                    );
                }
                "opening" => {
                    let mut n = 1;
                    if cmd_idx + 1 < config.commands.len()
                        && let Ok(val) = config.commands[cmd_idx + 1].parse::<i32>()
                            && val > 0 {
                                n = val;
                                cmd_idx += 1;
                            }
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.opening(
                        thresh,
                        config.lt,
                        n,
                        config.foreground,
                        config.background,
                    );
                }
                "closing" => {
                    let mut n = 1;
                    if cmd_idx + 1 < config.commands.len()
                        && let Ok(val) = config.commands[cmd_idx + 1].parse::<i32>()
                            && val > 0 {
                                n = val;
                                cmd_idx += 1;
                            }
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.closing(
                        thresh,
                        config.lt,
                        n,
                        config.foreground,
                        config.background,
                    );
                }
                "remove_isolated" => {
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.remove_isolated(
                        thresh,
                        config.lt,
                        config.foreground,
                        config.background,
                    );
                }
                "make_mono" => {
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.make_mono(
                        thresh,
                        config.lt,
                        config.foreground,
                        config.background,
                    );
                }
                "white_border" => {
                    let mut w = 1;
                    if cmd_idx + 1 < config.commands.len()
                        && let Ok(val) = config.commands[cmd_idx + 1].parse::<i32>()
                            && val > 0 {
                                w = val;
                                cmd_idx += 1;
                            }
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.white_border(w, config.background);
                }
                "shear" => {
                    if cmd_idx + 1 < config.commands.len() {
                        let offset: i32 = config.commands[cmd_idx + 1].parse()?;
                        cmd_idx += 1;
                        thresh = image.adapt_threshold(
                            thresh,
                            config.lt,
                            config.flags,
                            false,
                            &mut is_adapted,
                        );
                        image = image.shear(offset, config.background);
                    } else {
                        anyhow::bail!("shear command needs an argument");
                    }
                }
                "set_pixels_filter" => {
                    if cmd_idx + 1 < config.commands.len() {
                        let mask: i32 = config.commands[cmd_idx + 1].parse()?;
                        cmd_idx += 1;
                        thresh = image.adapt_threshold(
                            thresh,
                            config.lt,
                            config.flags,
                            false,
                            &mut is_adapted,
                        );
                        image = image.set_pixels_filter(
                            thresh,
                            config.lt,
                            mask,
                            config.foreground,
                            config.background,
                        );
                    } else {
                        anyhow::bail!("set_pixels_filter command needs an argument");
                    }
                }
                "keep_pixels_filter" => {
                    if cmd_idx + 1 < config.commands.len() {
                        let mask: i32 = config.commands[cmd_idx + 1].parse()?;
                        cmd_idx += 1;
                        thresh = image.adapt_threshold(
                            thresh,
                            config.lt,
                            config.flags,
                            false,
                            &mut is_adapted,
                        );
                        image = image.keep_pixels_filter(
                            thresh,
                            config.lt,
                            mask,
                            config.foreground,
                            config.background,
                        );
                    } else {
                        anyhow::bail!("keep_pixels_filter command needs an argument");
                    }
                }
                "dynamic_threshold" => {
                    if cmd_idx + 2 < config.commands.len() {
                        let ww: i32 = config.commands[cmd_idx + 1].parse()?;
                        let wh: i32 = config.commands[cmd_idx + 2].parse()?;
                        cmd_idx += 2;
                        thresh = image.adapt_threshold(
                            thresh,
                            config.lt,
                            config.flags,
                            false,
                            &mut is_adapted,
                        );
                        image = image.dynamic_threshold(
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
                }
                "rgb_threshold" => {
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.make_mono(
                        thresh,
                        LuminanceType::Minimum,
                        config.foreground,
                        config.background,
                    );
                }
                "r_threshold" => {
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.make_mono(
                        thresh,
                        LuminanceType::Red,
                        config.foreground,
                        config.background,
                    );
                }
                "g_threshold" => {
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.make_mono(
                        thresh,
                        LuminanceType::Green,
                        config.foreground,
                        config.background,
                    );
                }
                "b_threshold" => {
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.make_mono(
                        thresh,
                        LuminanceType::Blue,
                        config.foreground,
                        config.background,
                    );
                }
                "invert" => {
                    thresh = image.adapt_threshold(
                        thresh,
                        config.lt,
                        config.flags,
                        false,
                        &mut is_adapted,
                    );
                    image = image.invert(
                        thresh,
                        config.lt,
                        config.foreground,
                        config.background,
                    );
                }
                "gray_stretch" => {
                    if cmd_idx + 2 < config.commands.len() {
                        let mut t1: f64 = config.commands[cmd_idx + 1].parse()?;
                        let mut t2: f64 = config.commands[cmd_idx + 2].parse()?;
                        cmd_idx += 2;
                        if config.flags & ADJUST_GRAY != 0 {
                            if config.flags & VERBOSE != 0 {
                                eprintln!(" adjusting T1={:.2} and T2={:.2} to image", t1, t2);
                            }
                            let (min_val, max_val) = image.get_minmaxval(config.lt);
                            t1 = min_val + t1 / 100.0 * (max_val - min_val);
                            t2 = min_val + t2 / 100.0 * (max_val - min_val);
                            if config.flags & VERBOSE != 0 {
                                eprintln!(" adjusted to T1={:.2} and T2={:.2}", t1, t2);
                            }
                        }
                        thresh = image.adapt_threshold(
                            thresh,
                            config.lt,
                            config.flags,
                            false,
                            &mut is_adapted,
                        );
                        image = image.gray_stretch(t1, t2, config.lt);
                    } else {
                        anyhow::bail!("gray_stretch command needs two arguments");
                    }
                }
                "grayscale" => {
                    image = image.grayscale(config.lt);
                }
                "crop" => {
                    if cmd_idx + 4 < config.commands.len() {
                        let x: i32 = config.commands[cmd_idx + 1].parse()?;
                        let y: i32 = config.commands[cmd_idx + 2].parse()?;
                        let cw: i32 = config.commands[cmd_idx + 3].parse()?;
                        let ch: i32 = config.commands[cmd_idx + 4].parse()?;
                        cmd_idx += 4;
                        if config.flags & ADAPT_AFTER_CROP == 0 {
                            thresh = image.adapt_threshold(
                                thresh,
                                config.lt,
                                config.flags,
                                false,
                                &mut is_adapted,
                            );
                        }
                        image = image.crop(x, y, cw, ch);
                        if (config.flags & DEBUG_OUTPUT != 0)
                            || (config.flags & VERBOSE != 0)
                        {
                            eprintln!(
                                "  cropped image width: {}\n  cropped image height: {}",
                                image.width(),
                                image.height()
                            );
                        }
                        if (config.flags & DEBUG_OUTPUT != 0)
                            || (config.flags & PRINT_INFO != 0)
                            || (config.flags & VERBOSE != 0)
                        {
                            let (min_val, max_val) = image.get_minmaxval(config.lt);
                            eprintln!(
                                "  {:.2} <= lum <= {:.2} in cropped image (lum should be in [0,255])",
                                min_val, max_val
                            );
                        }
                        thresh = image.adapt_threshold(
                            thresh,
                            config.lt,
                            config.flags,
                            true,
                            &mut is_adapted,
                        );
                    } else {
                        anyhow::bail!("crop command needs 4 arguments");
                    }
                }
                "rotate" => {
                    if cmd_idx + 1 < config.commands.len() {
                        let theta: f64 = config.commands[cmd_idx + 1].parse()?;
                        cmd_idx += 1;
                        thresh = image.adapt_threshold(
                            thresh,
                            config.lt,
                            config.flags,
                            false,
                            &mut is_adapted,
                        );
                        image = image.rotate(theta, config.background);
                    } else {
                        anyhow::bail!("rotate command needs an argument");
                    }
                }
                "mirror" => {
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
                        image = image.mirror(dir);
                    } else {
                        anyhow::bail!("mirror command needs argument 'horiz' or 'vert'");
                    }
                }
                _ => {
                    anyhow::bail!("unknown command \"{}\"", cmd);
                }
            }
            cmd_idx += 1;
        }

        thresh = image.adapt_threshold(
            thresh,
            config.lt,
            config.flags,
            false,
            &mut is_adapted,
        );

        Ok((image, thresh))
    }
}
