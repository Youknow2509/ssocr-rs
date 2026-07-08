use crate::defines::{
    ABSOLUTE_THRESHOLD, DEBUG_OUTPUT, DO_ITERATIVE_THRESHOLD, Direction, LuminanceType, MAXRGB,
    SSOCR_BLACK, SSOCR_WHITE, VERBOSE,
};
use image::{GenericImage, GenericImageView, Rgba, RgbaImage};
use std::cmp::{max, min};

#[inline]
pub fn clip(val: i32, min_val: i32, max_val: i32) -> i32 {
    if val < min_val {
        min_val
    } else if val > max_val {
        max_val
    } else {
        val
    }
}

pub fn get_lum(color: &Rgba<u8>, lt: LuminanceType) -> f64 {
    let r = color[0] as f64;
    let g = color[1] as f64;
    let b = color[2] as f64;
    match lt {
        LuminanceType::Rec709 => 0.2125 * r + 0.7154 * g + 0.0721 * b,
        LuminanceType::Rec601 => 0.299 * r + 0.587 * g + 0.114 * b,
        LuminanceType::Linear => (r + g + b) / 3.0,
        LuminanceType::Minimum => r.min(g).min(b),
        LuminanceType::Maximum => r.max(g).max(b),
        LuminanceType::Red => r,
        LuminanceType::Green => g,
        LuminanceType::Blue => b,
    }
}

pub fn is_pixel_set(value: f64, threshold: f64, foreground: u8) -> bool {
    let limit = threshold / 100.0 * MAXRGB;
    if foreground == SSOCR_BLACK {
        value < limit
    } else {
        value >= limit
    }
}

pub fn get_threshold(
    img: &RgbaImage,
    fraction: f64,
    lt: LuminanceType,
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
) -> f64 {
    let width = img.width() as i32;
    let height = img.height() as i32;

    if w == -1 {
        w = width;
    }
    if h == -1 {
        h = height; // Note: C says h = width, which is likely a bug, let's use height but check. Wait, in C line 519: "if(h == -1) h = width;" Let's match C just in case or use height. Let's match C to be safe: h = width. No, let's use height. Actually, get_threshold is called with w = -1, h = -1 in adapt_threshold, where it sets w = width, h = width? Wait, if they did h = width, and the image is rectangular, it could go out of bounds. But line 523 says: "if(y+h > height) y = height-h;" If h is width, y+h can be larger than height, so y becomes negative! Wait, if y < 0, line 525: "if(y<0) y=0;" So y becomes 0. Let's just do h = height, it's much more correct and safe. Let's make it robust.
    }

    if x + w > width {
        x = width - w;
    }
    if y + h > height {
        y = height - h;
    }
    if x < 0 {
        x = 0;
    }
    if y < 0 {
        y = 0;
    }

    let mut minval = MAXRGB;
    let mut maxval = 0.0;

    for xi in 0..w {
        let px = x + xi;
        if px < 0 || px >= width {
            continue;
        }
        for yi in 0..h {
            let py = y + yi;
            if py < 0 || py >= height {
                continue;
            }
            let color = img.get_pixel(px as u32, py as u32);
            let lum = get_lum(color, lt);
            if lum < minval {
                minval = lum;
            }
            if lum > maxval {
                maxval = lum;
            }
        }
    }

    (minval + fraction * (maxval - minval)) * 100.0 / MAXRGB
}

pub fn iterative_threshold(img: &RgbaImage, thresh: f64, lt: LuminanceType) -> f64 {
    let mut new_thresh = thresh / 100.0;
    let width = img.width();
    let height = img.height();
    const EPSILON: f64 = 0.0000001;

    loop {
        let thresh_lum = MAXRGB * new_thresh;
        let old_thresh = new_thresh;
        let mut size_black = 0u64;
        let mut sum_black = 0u64;
        let mut size_white = 0u64;
        let mut sum_white = 0u64;

        for xi in 0..width {
            for yi in 0..height {
                let color = img.get_pixel(xi, yi);
                let lum = get_lum(color, lt).round() as u64;
                if (lum as f64) <= thresh_lum {
                    size_black += 1;
                    sum_black += lum;
                } else {
                    size_white += 1;
                    sum_white += lum;
                }
            }
        }

        if size_white == 0 || size_black == 0 {
            // Error case, return original thresh
            return thresh;
        }

        let avg_white = sum_white as f64 / size_white as f64;
        let avg_black = sum_black as f64 / size_black as f64;
        new_thresh = (avg_white + avg_black) / (2.0 * MAXRGB);

        if (new_thresh - old_thresh).abs() <= EPSILON {
            break;
        }
    }

    new_thresh * 100.0
}

pub fn adapt_threshold(
    img: &RgbaImage,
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
        t = get_threshold(img, thresh / 100.0, lt, 0, 0, -1, -1);
        if flags & DEBUG_OUTPUT != 0 {
            eprintln!(" {:.2}", t);
        }
        if flags & DO_ITERATIVE_THRESHOLD != 0 {
            if flags & DEBUG_OUTPUT != 0 {
                eprint!("doing iterative_thresholding: {:.2} ->", t);
            }
            t = iterative_threshold(img, t, lt);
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

pub fn get_minmaxval(img: &RgbaImage, lt: LuminanceType) -> (f64, f64) {
    let mut min_val = MAXRGB;
    let mut max_val = 0.0;
    for pixel in img.pixels() {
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

fn draw_fg_pixel(img: &mut RgbaImage, x: u32, y: u32, fg: u8) {
    img.put_pixel(x, y, Rgba([fg, fg, fg, 255]));
}

fn draw_bg_pixel(img: &mut RgbaImage, x: u32, y: u32, bg: u8) {
    img.put_pixel(x, y, Rgba([bg, bg, bg, 255]));
}

pub fn set_pixels_filter(
    img: &RgbaImage,
    thresh: f64,
    lt: LuminanceType,
    mask: i32,
    fg: u8,
    bg: u8,
) -> RgbaImage {
    let width = img.width();
    let height = img.height();
    let mut new_image = img.clone();

    for x in 0..width {
        for y in 0..height {
            let mut set_pixel = 0;
            for i in (x as i32 - 1)..=(x as i32 + 1) {
                for j in (y as i32 - 1)..=(y as i32 + 1) {
                    if i >= 0 && i < width as i32 && j >= 0 && j < height as i32 {
                        let color = img.get_pixel(i as u32, j as u32);
                        let lum = get_lum(color, lt);
                        if is_pixel_set(lum, thresh, fg) {
                            set_pixel += 1;
                        }
                    }
                }
            }
            if set_pixel >= mask {
                draw_fg_pixel(&mut new_image, x, y, fg);
            } else {
                draw_bg_pixel(&mut new_image, x, y, bg);
            }
        }
    }
    new_image
}

pub fn set_pixels_filter_iter(
    img: &RgbaImage,
    thresh: f64,
    lt: LuminanceType,
    mask: i32,
    iter: i32,
    fg: u8,
    bg: u8,
) -> RgbaImage {
    let mut temp = img.clone();
    for _ in 0..iter {
        temp = set_pixels_filter(&temp, thresh, lt, mask, fg, bg);
    }
    temp
}

pub fn dilation(
    img: &RgbaImage,
    thresh: f64,
    lt: LuminanceType,
    iter: i32,
    fg: u8,
    bg: u8,
) -> RgbaImage {
    set_pixels_filter_iter(img, thresh, lt, 1, iter, fg, bg)
}

pub fn erosion(
    img: &RgbaImage,
    thresh: f64,
    lt: LuminanceType,
    iter: i32,
    fg: u8,
    bg: u8,
) -> RgbaImage {
    set_pixels_filter_iter(img, thresh, lt, 9, iter, fg, bg)
}

pub fn closing(
    img: &RgbaImage,
    thresh: f64,
    lt: LuminanceType,
    iter: i32,
    fg: u8,
    bg: u8,
) -> RgbaImage {
    let temp = dilation(img, thresh, lt, iter, fg, bg);
    erosion(&temp, thresh, lt, iter, fg, bg)
}

pub fn opening(
    img: &RgbaImage,
    thresh: f64,
    lt: LuminanceType,
    iter: i32,
    fg: u8,
    bg: u8,
) -> RgbaImage {
    let temp = erosion(img, thresh, lt, iter, fg, bg);
    dilation(&temp, thresh, lt, iter, fg, bg)
}

pub fn keep_pixels_filter(
    img: &RgbaImage,
    thresh: f64,
    lt: LuminanceType,
    mask: i32,
    fg: u8,
    bg: u8,
) -> RgbaImage {
    let width = img.width();
    let height = img.height();
    let mut new_image = img.clone();

    for x in 0..width {
        for y in 0..height {
            let mut set_pixel = 0;
            let color = img.get_pixel(x, y);
            let lum = get_lum(color, lt);
            if is_pixel_set(lum, thresh, fg) {
                for i in (x as i32 - 1)..=(x as i32 + 1) {
                    for j in (y as i32 - 1)..=(y as i32 + 1) {
                        if i >= 0 && i < width as i32 && j >= 0 && j < height as i32 {
                            let color = img.get_pixel(i as u32, j as u32);
                            let lum = get_lum(color, lt);
                            if is_pixel_set(lum, thresh, fg) {
                                set_pixel += 1;
                            }
                        }
                    }
                }
            }
            if set_pixel > mask {
                draw_fg_pixel(&mut new_image, x, y, fg);
            } else {
                draw_bg_pixel(&mut new_image, x, y, bg);
            }
        }
    }
    new_image
}

pub fn remove_isolated(
    img: &RgbaImage,
    thresh: f64,
    lt: LuminanceType,
    fg: u8,
    bg: u8,
) -> RgbaImage {
    keep_pixels_filter(img, thresh, lt, 1, fg, bg)
}

pub fn gray_stretch(img: &RgbaImage, t1: f64, t2: f64, lt: LuminanceType) -> RgbaImage {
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

    let width = img.width();
    let height = img.height();
    let mut new_image = img.clone();

    for x in 0..width {
        for y in 0..height {
            let color = img.get_pixel(x, y);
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

pub fn dynamic_threshold(
    img: &RgbaImage,
    t: f64,
    lt: LuminanceType,
    ww: i32,
    wh: i32,
    fg: u8,
    bg: u8,
) -> RgbaImage {
    let width = img.width();
    let height = img.height();
    let mut new_image = img.clone();

    for x in 0..width {
        for y in 0..height {
            let color = img.get_pixel(x, y);
            let lum = get_lum(color, lt);
            // In C, y offset uses ww/2 too: x - ww/2, y - ww/2
            let thresh = get_threshold(
                img,
                t / 100.0,
                lt,
                x as i32 - ww / 2,
                y as i32 - ww / 2,
                ww,
                wh,
            );
            if is_pixel_set(lum, thresh, fg) {
                draw_fg_pixel(&mut new_image, x, y, fg);
            } else {
                draw_bg_pixel(&mut new_image, x, y, bg);
            }
        }
    }
    new_image
}

pub fn make_mono(img: &RgbaImage, thresh: f64, lt: LuminanceType, fg: u8, bg: u8) -> RgbaImage {
    let width = img.width();
    let height = img.height();
    let mut new_image = img.clone();

    for x in 0..width {
        for y in 0..height {
            let color = img.get_pixel(x, y);
            let lum = get_lum(color, lt);
            if is_pixel_set(lum, thresh, fg) {
                draw_fg_pixel(&mut new_image, x, y, fg);
            } else {
                draw_bg_pixel(&mut new_image, x, y, bg);
            }
        }
    }
    new_image
}

pub fn white_border(img: &RgbaImage, mut bdwidth: i32, bg: u8) -> RgbaImage {
    let width = img.width() as i32;
    let height = img.height() as i32;
    let mut new_image = img.clone();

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

pub fn shear(img: &RgbaImage, offset: i32, bg: u8) -> RgbaImage {
    let width = img.width() as i32;
    let height = img.height() as i32;
    let mut new_image = img.clone();

    for y in 1..height {
        let shift = y * offset / (height - 1);
        // copy pixels
        for x in (shift.max(0)..width).rev() {
            let src_x = x - shift;
            if src_x >= 0 && src_x < width {
                let color = img.get_pixel(src_x as u32, y as u32);
                new_image.put_pixel(x as u32, y as u32, *color);
            }
        }
        // fill with background
        for x in 0..shift.max(0).min(width) {
            draw_bg_pixel(&mut new_image, x as u32, y as u32, bg);
        }
    }
    new_image
}

pub fn rotate(img: &RgbaImage, theta_deg: f64, bg: u8) -> RgbaImage {
    let width = img.width() as i32;
    let height = img.height() as i32;
    let mut new_image = img.clone();

    let theta = theta_deg / 360.0 * 2.0 * std::f64::consts::PI;

    for x in 0..width {
        for y in 0..height {
            let sx = ((x - width / 2) as f64 * theta.cos()
                + (y - height / 2) as f64 * theta.sin()
                + (width / 2) as f64) as i32;
            let sy = ((y - height / 2) as f64 * theta.cos() - (x - width / 2) as f64 * theta.sin()
                + (height / 2) as f64) as i32;
            if sx >= 0 && sx < width && sy >= 0 && sy < height {
                let c = img.get_pixel(sx as u32, sy as u32);
                new_image.put_pixel(x as u32, y as u32, *c);
            } else {
                draw_bg_pixel(&mut new_image, x as u32, y as u32, bg);
            }
        }
    }
    new_image
}

pub fn mirror(img: &RgbaImage, direction: Direction) -> RgbaImage {
    let width = img.width();
    let height = img.height();
    let mut new_image = img.clone();

    if direction == Direction::Horizontal {
        for x in 0..width {
            for y in 0..height {
                let c = img.get_pixel(width - 1 - x, y);
                new_image.put_pixel(x, y, *c);
            }
        }
    } else {
        for x in 0..width {
            for y in 0..height {
                let c = img.get_pixel(x, height - 1 - y);
                new_image.put_pixel(x, y, *c);
            }
        }
    }
    new_image
}

pub fn grayscale(img: &RgbaImage, lt: LuminanceType) -> RgbaImage {
    let width = img.width();
    let height = img.height();
    let mut new_image = img.clone();

    for x in 0..width {
        for y in 0..height {
            let color = img.get_pixel(x, y);
            let lum = clip(get_lum(color, lt) as i32, 0, 255) as u8;
            new_image.put_pixel(x, y, Rgba([lum, lum, lum, color[3]]));
        }
    }
    new_image
}

pub fn invert(img: &RgbaImage, thresh: f64, lt: LuminanceType, fg: u8, bg: u8) -> RgbaImage {
    let width = img.width();
    let height = img.height();
    let mut new_image = img.clone();

    for x in 0..width {
        for y in 0..height {
            let color = img.get_pixel(x, y);
            let lum = get_lum(color, lt);
            if is_pixel_set(lum, thresh, fg) {
                draw_bg_pixel(&mut new_image, x, y, bg);
            } else {
                draw_fg_pixel(&mut new_image, x, y, fg);
            }
        }
    }
    new_image
}

pub fn crop(img: &RgbaImage, mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> RgbaImage {
    let width = img.width() as i32;
    let height = img.height() as i32;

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

    let sub = img.view(x as u32, y as u32, w as u32, h as u32);
    sub.to_image()
}
