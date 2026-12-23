//! Vector SVG rasterization (`resvg`) and PNG decoding into Bevy [`Image`] values.

#[cfg(test)]
mod tests;

use std::fs;
use std::path::Path;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};

use crate::Error;

/// Maximum permitted media file size (16 MiB) to guard against unbounded reads.
pub const MAX_MEDIA_BYTES: u64 = 16 * 1024 * 1024;
/// Maximum permitted rasterization dimension on either axis.
pub const MAX_RASTER_DIM: u32 = 2048;

/// Reads a bounded media file from disk.
///
/// # Errors
///
/// [`Error::Read`] on I/O failure or [`Error::TooLarge`] when the file exceeds
/// [`MAX_MEDIA_BYTES`].
pub fn read_bounded(path: &Path) -> Result<Vec<u8>, Error> {
    let meta = fs::metadata(path).map_err(|source| Error::Read {
        path: path.to_owned(),
        source,
    })?;
    if meta.len() > MAX_MEDIA_BYTES {
        return Err(Error::TooLarge {
            path: path.to_owned(),
            limit: MAX_MEDIA_BYTES,
        });
    }
    fs::read(path).map_err(|source| Error::Read {
        path: path.to_owned(),
        source,
    })
}

/// Rasterizes SVG bytes to a straight-alpha RGBA8 Bevy [`Image`] of `width` × `height`
/// pixels (clamped to `1..=MAX_RASTER_DIM`).
///
/// # Errors
///
/// [`Error::InvalidSvg`] when the SVG XML cannot be parsed or has non-positive bounds.
pub fn rasterize_svg(bytes: &[u8], origin: &Path, width: u32, height: u32) -> Result<Image, Error> {
    let w = width.clamp(1, MAX_RASTER_DIM);
    let h = height.clamp(1, MAX_RASTER_DIM);
    let options = resvg::usvg::Options::default();
    let resolvers = resvg::usvg::Resolvers::default();
    let tree = resvg::usvg::Tree::from_data(bytes, &options, &resolvers).map_err(|err| {
        Error::InvalidSvg {
            path: origin.to_owned(),
            detail: err.to_string(),
        }
    })?;
    let size = tree.size();
    if size.width() <= 0.0 || size.height() <= 0.0 {
        return Err(Error::InvalidSvg {
            path: origin.to_owned(),
            detail: "SVG has zero width or height".into(),
        });
    }
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h).ok_or_else(|| Error::InvalidSvg {
        path: origin.to_owned(),
        detail: format!("cannot allocate {w}x{h} pixmap"),
    })?;
    let sx = w as f32 / size.width();
    let sy = h as f32 / size.height();
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(sx, sy),
        &mut pixmap.as_mut(),
    );
    let rgba = unpremultiply(pixmap.data());
    let mut image = Image::default_uninit();
    image.texture_descriptor.size.width = w;
    image.texture_descriptor.size.height = h;
    image.data = Some(rgba);
    image.asset_usage = RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD;
    Ok(image)
}

/// Loads an `.svg` (rasterized to `width` × `height`) or `.png` file into a Bevy [`Image`].
///
/// # Errors
///
/// [`Error::Read`], [`Error::TooLarge`], [`Error::InvalidSvg`], or [`Error::InvalidImage`].
pub fn load_image_file(path: &Path, width: u32, height: u32) -> Result<Image, Error> {
    let bytes = read_bounded(path)?;
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("svg") => rasterize_svg(&bytes, path, width, height),
        Some("png") => Image::from_buffer(
            &bytes,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::Default,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        )
        .map_err(|err| Error::InvalidImage {
            path: path.to_owned(),
            detail: err.to_string(),
        }),
        other => Err(Error::InvalidImage {
            path: path.to_owned(),
            detail: format!("unsupported image extension: {}", other.unwrap_or("<none>")),
        }),
    }
}

/// Converts premultiplied RGBA8 pixels from `tiny-skia` into straight RGBA8 for Bevy UI.
fn unpremultiply(src: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len());
    for px in src.as_chunks::<4>().0 {
        let a = px[3];
        if a == 0 || a == 255 {
            out.extend_from_slice(px);
        } else {
            let af = u16::from(a);
            let un = |c: u8| ((u16::from(c) * 255 + af / 2) / af).min(255) as u8;
            out.push(un(px[0]));
            out.push(un(px[1]));
            out.push(un(px[2]));
            out.push(a);
        }
    }
    out
}
