//! Binary entry point for `ssocr-rs`.
//!
//! This module executes the image processing pipelines, detects digit regions
//! in the processed image, and decodes the seven-segment displays.

use ssocr_rs::cli;
use ssocr_rs::constants::{self, PROG};
use ssocr_rs::imgproc::{Thresholdable, Pipeline};
use ssocr_rs::ocr::OcrEngine;

use anyhow::Result;
use std::io::Read;

/// The main entry point of the `ssocr-rs` CLI tool.
fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let config = cli::parse_args(&args)?;

    let image = if config.image_file == "-" {
        if config.flags & constants::VERBOSE != 0 {
            eprintln!("reading image from standard input");
        }
        let mut buffer = Vec::new();
        std::io::stdin().read_to_end(&mut buffer)?;
        image::load_from_memory(&buffer)?.to_rgba8()
    } else {
        image::open(&config.image_file)?.to_rgba8()
    };

    if (config.flags & constants::DEBUG_OUTPUT != 0) || (config.flags & constants::PRINT_INFO != 0) {
        eprintln!("image width: {}\nimage height: {}", image.width(), image.height());
        let (min_val, max_val) = image.get_minmaxval(config.lt);
        eprintln!(
            "{:.2} <= lum <= {:.2} (lum should be in [0,255])",
            min_val, max_val
        );
    }

    // Process pipeline commands
    if config.flags & constants::VERBOSE != 0 && !config.commands.is_empty() {
        eprint!("got commands");
        for cmd in &config.commands {
            eprint!(" {}", cmd);
        }
        eprintln!();
    }

    let (processed_image, final_thresh) = image.run_pipeline(&config)?;

    // Output image if requested
    if let Some(ref out_file) = config.output_file {
        processed_image.save(out_file)?;
    }

    if config.flags & constants::PROCESS_ONLY != 0 {
        std::process::exit(3);
    }

    // Call the OCR engine directly from the library
    match processed_image.run_ocr(final_thresh, &config) {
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
