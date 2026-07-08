//! Morphological operations and neighborhood filters.

use crate::constants::{LuminanceType, MAXRGB, SSOCR_BLACK};
use crate::imgproc::Morphology;
use crate::imgproc::utils::{get_lum};
use image::{Rgba, RgbaImage};

impl Morphology for RgbaImage {
    fn set_pixels_filter(
        &self,
        thresh: f64,
        lt: LuminanceType,
        mask: i32,
        fg: u8,
        bg: u8,
    ) -> RgbaImage {
        let width = self.width();
        let height = self.height();
        let mut new_image = RgbaImage::new(width, height);
        let limit = thresh / 100.0 * MAXRGB;

        // Precompute set pixels state in a flat 1D vector to avoid repeating luminance math up to 9x per pixel
        let mut is_set = vec![false; (width * height) as usize];
        for y in 0..height {
            let row_offset = (y * width) as usize;
            for x in 0..width {
                let color = self.get_pixel(x, y);
                let lum = get_lum(color, lt);
                is_set[row_offset + x as usize] = if fg == SSOCR_BLACK { lum < limit } else { lum >= limit };
            }
        }

        for y in 0..height {
            for x in 0..width {
                let mut count = 0;
                for dy in -1..=1 {
                    let py = y as i32 + dy;
                    if py >= 0 && py < height as i32 {
                        let row_offset = (py * width as i32) as usize;
                        for dx in -1..=1 {
                            let px = x as i32 + dx;
                            if px >= 0 && px < width as i32 {
                                if is_set[row_offset + px as usize] {
                                    count += 1;
                                }
                            }
                        }
                    }
                }
                let val = if count >= mask { fg } else { bg };
                new_image.put_pixel(x, y, Rgba([val, val, val, 255]));
            }
        }
        new_image
    }

    fn set_pixels_filter_iter(
        &self,
        thresh: f64,
        lt: LuminanceType,
        mask: i32,
        iter: i32,
        fg: u8,
        bg: u8,
    ) -> RgbaImage {
        let mut temp = self.clone();
        for _ in 0..iter {
            temp = temp.set_pixels_filter(thresh, lt, mask, fg, bg);
        }
        temp
    }

    fn dilation(
        &self,
        thresh: f64,
        lt: LuminanceType,
        iter: i32,
        fg: u8,
        bg: u8,
    ) -> RgbaImage {
        self.set_pixels_filter_iter(thresh, lt, 1, iter, fg, bg)
    }

    fn erosion(
        &self,
        thresh: f64,
        lt: LuminanceType,
        iter: i32,
        fg: u8,
        bg: u8,
    ) -> RgbaImage {
        self.set_pixels_filter_iter(thresh, lt, 9, iter, fg, bg)
    }

    fn closing(
        &self,
        thresh: f64,
        lt: LuminanceType,
        iter: i32,
        fg: u8,
        bg: u8,
    ) -> RgbaImage {
        let temp = self.dilation(thresh, lt, iter, fg, bg);
        temp.erosion(thresh, lt, iter, fg, bg)
    }

    fn opening(
        &self,
        thresh: f64,
        lt: LuminanceType,
        iter: i32,
        fg: u8,
        bg: u8,
    ) -> RgbaImage {
        let temp = self.erosion(thresh, lt, iter, fg, bg);
        temp.dilation(thresh, lt, iter, fg, bg)
    }

    fn keep_pixels_filter(
        &self,
        thresh: f64,
        lt: LuminanceType,
        mask: i32,
        fg: u8,
        bg: u8,
    ) -> RgbaImage {
        let width = self.width();
        let height = self.height();
        let mut new_image = RgbaImage::new(width, height);
        let limit = thresh / 100.0 * MAXRGB;

        // Precompute set pixels state
        let mut is_set = vec![false; (width * height) as usize];
        for y in 0..height {
            let row_offset = (y * width) as usize;
            for x in 0..width {
                let color = self.get_pixel(x, y);
                let lum = get_lum(color, lt);
                is_set[row_offset + x as usize] = if fg == SSOCR_BLACK { lum < limit } else { lum >= limit };
            }
        }

        for y in 0..height {
            for x in 0..width {
                let idx = (y * width + x) as usize;
                if is_set[idx] {
                    let mut count = 0;
                    for dy in -1..=1 {
                        let py = y as i32 + dy;
                        if py >= 0 && py < height as i32 {
                            let row_offset = (py * width as i32) as usize;
                            for dx in -1..=1 {
                                let px = x as i32 + dx;
                                if px >= 0 && px < width as i32 {
                                    if is_set[row_offset + px as usize] {
                                        count += 1;
                                    }
                                }
                            }
                        }
                    }
                    let val = if count > mask { fg } else { bg };
                    new_image.put_pixel(x, y, Rgba([val, val, val, 255]));
                } else {
                    new_image.put_pixel(x, y, Rgba([bg, bg, bg, 255]));
                }
            }
        }
        new_image
    }

    fn remove_isolated(&self, thresh: f64, lt: LuminanceType, fg: u8, bg: u8) -> RgbaImage {
        self.keep_pixels_filter(thresh, lt, 1, fg, bg)
    }
}
