//! Geometric transformation operations.

use crate::constants::Direction;
use crate::imgproc::Transformable;
use image::{GenericImageView, Rgba, RgbaImage};

impl Transformable for RgbaImage {
    fn crop(&self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> RgbaImage {
        let width = self.width() as i32;
        let height = self.height() as i32;

        if x < 0 {
            x = 0;
        }
        if y < 0 {
            y = 0;
        }
        if x >= width {
            x = width - 1;
        }
        if y >= height {
            y = height - 1;
        }
        if x + w > width {
            w = width - x;
        }
        if y + h > height {
            h = height - y;
        }

        if w <= 0 || h <= 0 {
            return RgbaImage::new(1, 1);
        }

        let sub = self.view(x as u32, y as u32, w as u32, h as u32);
        sub.to_image()
    }

    fn shear(&self, offset: i32, bg: u8) -> RgbaImage {
        let width = self.width() as i32;
        let height = self.height() as i32;
        let mut new_image = self.clone();

        for y in 1..height {
            let shift = y * offset / (height - 1);
            // Copy shifted pixels
            for x in (shift.max(0)..width).rev() {
                let src_x = x - shift;
                if src_x >= 0 && src_x < width {
                    let color = self.get_pixel(src_x as u32, y as u32);
                    new_image.put_pixel(x as u32, y as u32, *color);
                }
            }
            // Pad exposed columns with background
            for x in 0..shift.max(0).min(width) {
                new_image.put_pixel(x as u32, y as u32, Rgba([bg, bg, bg, 255]));
            }
        }
        new_image
    }

    fn rotate(&self, theta_deg: f64, bg: u8) -> RgbaImage {
        let width = self.width() as i32;
        let height = self.height() as i32;
        let mut new_image = self.clone();

        let theta = theta_deg / 360.0 * 2.0 * std::f64::consts::PI;

        for y in 0..height {
            for x in 0..width {
                let sx = ((x - width / 2) as f64 * theta.cos()
                    + (y - height / 2) as f64 * theta.sin()
                    + (width / 2) as f64) as i32;
                let sy = ((y - height / 2) as f64 * theta.cos() - (x - width / 2) as f64 * theta.sin()
                    + (height / 2) as f64) as i32;
                if sx >= 0 && sx < width && sy >= 0 && sy < height {
                    let c = self.get_pixel(sx as u32, sy as u32);
                    new_image.put_pixel(x as u32, y as u32, *c);
                } else {
                    new_image.put_pixel(x as u32, y as u32, Rgba([bg, bg, bg, 255]));
                }
            }
        }
        new_image
    }

    fn mirror(&self, direction: Direction) -> RgbaImage {
        let width = self.width();
        let height = self.height();
        let mut new_image = self.clone();

        if direction == Direction::Horizontal {
            for y in 0..height {
                for x in 0..width {
                    let c = self.get_pixel(width - 1 - x, y);
                    new_image.put_pixel(x, y, *c);
                }
            }
        } else {
            for y in 0..height {
                for x in 0..width {
                    let c = self.get_pixel(x, height - 1 - y);
                    new_image.put_pixel(x, y, *c);
                }
            }
        }
        new_image
    }

    fn white_border(&self, mut bdwidth: i32, bg: u8) -> RgbaImage {
        let width = self.width() as i32;
        let height = self.height() as i32;
        let mut new_image = self.clone();

        if bdwidth > width / 2 {
            bdwidth = width / 2;
        }
        if bdwidth > height / 2 {
            bdwidth = height / 2;
        }

        for x in 0..bdwidth {
            for y in x..(height - x) {
                new_image.put_pixel(x as u32, y as u32, Rgba([bg, bg, bg, 255]));
                new_image.put_pixel((width - 1 - x) as u32, y as u32, Rgba([bg, bg, bg, 255]));
            }
        }
        for y in 0..bdwidth {
            for x in y..(width - y) {
                new_image.put_pixel(x as u32, y as u32, Rgba([bg, bg, bg, 255]));
                new_image.put_pixel(x as u32, (height - 1 - y) as u32, Rgba([bg, bg, bg, 255]));
            }
        }

        new_image
    }
}
