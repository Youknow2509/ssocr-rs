//! Thresholding and color conversion operations.

use crate::constants::{LuminanceType, MAXRGB, SSOCR_BLACK, ABSOLUTE_THRESHOLD, DEBUG_OUTPUT, DO_ITERATIVE_THRESHOLD, VERBOSE};
use crate::imgproc::Thresholdable;
use crate::imgproc::utils::{clip, get_lum, get_threshold, iterative_threshold};
use image::{Rgba, RgbaImage};

impl Thresholdable for RgbaImage {
    fn make_mono(&self, thresh: f64, lt: LuminanceType, fg: u8, bg: u8) -> RgbaImage {
        let width = self.width();
        let height = self.height();
        let mut new_image = RgbaImage::new(width, height);
        let limit = thresh / 100.0 * MAXRGB;

        for y in 0..height {
            for x in 0..width {
                let color = self.get_pixel(x, y);
                let lum = get_lum(color, lt);
                let is_set = if fg == SSOCR_BLACK { lum < limit } else { lum >= limit };
                let val = if is_set { fg } else { bg };
                new_image.put_pixel(x, y, Rgba([val, val, val, 255]));
            }
        }
        new_image
    }

    fn dynamic_threshold(
        &self,
        t: f64,
        lt: LuminanceType,
        ww: i32,
        wh: i32,
        fg: u8,
        bg: u8,
    ) -> RgbaImage {
        let width = self.width();
        let height = self.height();
        let mut new_image = RgbaImage::new(width, height);

        for y in 0..height {
            for x in 0..width {
                let color = self.get_pixel(x, y);
                let lum = get_lum(color, lt);
                let thresh = get_threshold(
                    self,
                    t / 100.0,
                    lt,
                    x as i32 - ww / 2,
                    y as i32 - ww / 2,
                    ww,
                    wh,
                );
                let limit = thresh / 100.0 * MAXRGB;
                let is_set = if fg == SSOCR_BLACK { lum < limit } else { lum >= limit };
                let val = if is_set { fg } else { bg };
                new_image.put_pixel(x, y, Rgba([val, val, val, 255]));
            }
        }
        new_image
    }

    fn gray_stretch(&self, t1: f64, t2: f64, lt: LuminanceType) -> RgbaImage {
        if t1 >= t2 {
            eprintln!("error: gray_stretch(): t1={:.2} >= t2={:.2}", t1, t2);
            std::process::exit(99);
        }
        if t1 <= 0.0 {
            eprintln!("error: gray_stretch(): t1={:.2} <= 0.0", t1);
            std::process::exit(99);
        }
        if t2 >= MAXRGB {
            eprintln!("error: gray_stretch(): t2={:.2} >= 255.0", t2);
            std::process::exit(99);
        }

        let width = self.width();
        let height = self.height();
        let mut new_image = RgbaImage::new(width, height);

        for y in 0..height {
            for x in 0..width {
                let color = self.get_pixel(x, y);
                let lum = get_lum(color, lt);
                let alpha = color[3];

                let new_lum = if lum <= t1 {
                    0
                } else if lum >= t2 {
                    255
                } else {
                    clip(((lum - t1) * 255.0 / (t2 - t1)) as i32, 0, 255) as u8
                };

                new_image.put_pixel(x, y, Rgba([new_lum, new_lum, new_lum, alpha]));
            }
        }
        new_image
    }

    fn grayscale(&self, lt: LuminanceType) -> RgbaImage {
        let width = self.width();
        let height = self.height();
        let mut new_image = RgbaImage::new(width, height);

        for y in 0..height {
            for x in 0..width {
                let color = self.get_pixel(x, y);
                let lum = clip(get_lum(color, lt) as i32, 0, 255) as u8;
                new_image.put_pixel(x, y, Rgba([lum, lum, lum, color[3]]));
            }
        }
        new_image
    }

    fn invert(&self, thresh: f64, lt: LuminanceType, fg: u8, bg: u8) -> RgbaImage {
        let width = self.width();
        let height = self.height();
        let mut new_image = RgbaImage::new(width, height);
        let limit = thresh / 100.0 * MAXRGB;

        for y in 0..height {
            for x in 0..width {
                let color = self.get_pixel(x, y);
                let lum = get_lum(color, lt);
                let is_set = if fg == SSOCR_BLACK { lum < limit } else { lum >= limit };
                let val = if is_set { bg } else { fg };
                new_image.put_pixel(x, y, Rgba([val, val, val, 255]));
            }
        }
        new_image
    }

    fn get_minmaxval(&self, lt: LuminanceType) -> (f64, f64) {
        let mut min_val = MAXRGB;
        let mut max_val = 0.0;
        for pixel in self.pixels() {
            let lum = get_lum(pixel, lt).clamp(0.0, 255.0);
            if lum < min_val {
                min_val = lum;
            }
            if lum > max_val {
                max_val = lum;
            }
        }
        (min_val, max_val)
    }

    fn adapt_threshold(
        &self,
        thresh: f64,
        lt: LuminanceType,
        flags: u32,
        force_update: bool,
        is_adapted: &mut bool,
    ) -> f64 {
        let mut t = thresh;
        if *is_adapted && !force_update {
            if flags & DEBUG_OUTPUT != 0 {
                eprintln!("threshold is already adjusted to image");
            }
        } else if flags & ABSOLUTE_THRESHOLD == 0 {
            if flags & DEBUG_OUTPUT != 0 {
                eprint!("adjusting threshold to image: {:.2} ->", t);
            }
            t = get_threshold(self, thresh / 100.0, lt, 0, 0, -1, -1);
            if flags & DEBUG_OUTPUT != 0 {
                eprintln!(" {:.2}", t);
            }
            if flags & DO_ITERATIVE_THRESHOLD != 0 {
                if flags & DEBUG_OUTPUT != 0 {
                    eprint!("doing iterative_thresholding: {:.2} ->", t);
                }
                t = iterative_threshold(self, t, lt);
                if flags & DEBUG_OUTPUT != 0 {
                    eprintln!(" {:.2}", t);
                }
            }
            *is_adapted = true;
        }
        if (flags & VERBOSE != 0) || (flags & DEBUG_OUTPUT != 0) {
            eprintln!("using threshold {:.2}", t);
        }
        t
    }
}
