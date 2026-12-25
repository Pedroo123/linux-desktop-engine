//! PNG input and output.

use std::{fs::File, io::BufReader, io::BufWriter, path::Path};

use super::Canvas;
use crate::error::{Error, Result, msg};

const MAX_SIDE: u32 = 8192;

pub fn load_png(path: &Path) -> Result<Canvas> {
    let mut decoder = png::Decoder::new(BufReader::new(File::open(path)?));
    decoder.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info().map_err(msg)?;
    let (width, height) = (reader.info().width, reader.info().height);
    if width > MAX_SIDE || height > MAX_SIDE {
        return Err(Error::Message(format!("image is larger than {MAX_SIDE}px")));
    }
    let size = reader.output_buffer_size().ok_or_else(|| msg("image too large"))?;
    let mut buffer = vec![0; size];
    let info = reader.next_frame(&mut buffer).map_err(msg)?;
    buffer.truncate(info.buffer_size());
    let pixels = match info.color_type {
        png::ColorType::Rgba => buffer,
        png::ColorType::GrayscaleAlpha => buffer
            .chunks_exact(2)
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        other => return Err(Error::Message(format!("unsupported PNG format: {other:?}"))),
    };
    Ok(Canvas { width: width as i32, height: height as i32, pixels })
}

pub fn save_png(canvas: &Canvas, path: &Path) -> Result<()> {
    let file = BufWriter::new(File::create(path)?);
    let mut encoder = png::Encoder::new(file, canvas.width as u32, canvas.height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .map_err(msg)?
        .write_image_data(&canvas.pixels)
        .map_err(msg)
}
