//! Pure-Rust CPU triangle rasterizer and clipping-mask compositor for `mocari` drawable
//! meshes. Produces straight-alpha RGBA8 buffers ready for Bevy [`Image`](bevy::image::Image).

use mocari::assets::DecodedTexture;
use mocari::moc3::{Moc3CanvasInfo, Moc3DrawableBlendMode, Moc3DrawableMesh};
use mocari::render::common::{DrawableInfo, draw_order_indices};

/// Portrait framing transform mapping Cubism model coordinates to output pixels.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PortraitFrame {
    pub(crate) reverse_y: bool,
    pub(crate) center_x: f32,
    pub(crate) top_y: f32,
    pub(crate) pixels_per_unit: f32,
    pub(crate) half_width: f32,
}

impl PortraitFrame {
    /// Computes an automatic bust/portrait framing from the visible meshes of a model,
    /// refined by user `scale`, `offset_x`, and `offset_y`.
    pub(crate) fn compute(
        meshes: &[Moc3DrawableMesh],
        canvas: Moc3CanvasInfo,
        width: u32,
        height: u32,
        scale: f32,
        offset_x: f32,
        offset_y: f32,
    ) -> Self {
        let reverse_y = canvas.reverse_y_coordinate();
        let (min_x, max_x, min_y, max_y) = visible_bounds(meshes, reverse_y).unwrap_or_else(|| {
            let half_w = (canvas.width() * 0.5).max(0.5);
            let half_h = (canvas.height() * 0.5).max(0.5);
            (-half_w, half_w, -half_h, half_h)
        });

        let model_w = (max_x - min_x).max(0.01);
        let model_h = (max_y - min_y).max(0.01);
        let zoom = scale.clamp(0.1, 10.0);

        // Full-body / 3/4 models are framed as an upper-body bust so the face, eyes, and
        // mouth remain expressive inside a portrait stage; bust/chibi models fit whole.
        let (base_view_h, base_top_y) = if model_h > model_w * 1.15 {
            (model_h * 0.54, max_y + model_h * 0.03)
        } else {
            let pad = model_h * 0.06;
            (model_h + pad * 2.0, max_y + pad)
        };

        let view_h = (base_view_h / zoom).max(0.01);
        let pixels_per_unit = height.max(1) as f32 / view_h;
        let view_w = width.max(1) as f32 / pixels_per_unit;

        let center_x = (min_x + max_x) * 0.5 - offset_x * view_w;
        // When zooming in on a bust, keep the head anchored near the top edge rather than
        // drifting off-screen.
        let zoom_head_anchor = (base_view_h - view_h) * 0.25;
        let top_y = base_top_y - zoom_head_anchor + offset_y * view_h;

        Self {
            reverse_y,
            center_x,
            top_y,
            pixels_per_unit,
            half_width: width as f32 * 0.5,
        }
    }

    #[inline]
    pub(crate) fn project(self, pos: [f32; 2]) -> [f32; 2] {
        let y_up = if self.reverse_y { -pos[1] } else { pos[1] };
        [
            (pos[0] - self.center_x) * self.pixels_per_unit + self.half_width,
            (self.top_y - y_up) * self.pixels_per_unit,
        ]
    }
}

/// Reusable zero-allocation scratch buffers for per-frame Live2D software rasterization.
#[derive(Debug, Default)]
pub(crate) struct RasterScratch {
    /// Premultiplied RGBA float accumulation buffer (`width * height`).
    accum: Vec<[f32; 4]>,
    /// Single-channel clipping mask buffer (`width * height`, `0..=255`).
    mask: Vec<u8>,
    /// Projected screen coordinates for the currently rasterized mesh.
    screen_pts: Vec<[f32; 2]>,
    /// Projected screen coordinates for a mask mesh.
    mask_pts: Vec<[f32; 2]>,
    /// Drawable metadata used for `mocari::render::common::draw_order_indices`.
    drawables: Vec<DrawableInfo>,
}

/// Rasterizes all visible `meshes` into a straight-alpha RGBA8 slice `out_rgba`
/// (`width * height * 4` bytes).
pub(crate) fn rasterize_meshes(
    meshes: &[Moc3DrawableMesh],
    textures: &[DecodedTexture],
    frame: PortraitFrame,
    width: u32,
    height: u32,
    scratch: &mut RasterScratch,
    out_rgba: &mut [u8],
) {
    let w = width as usize;
    let h = height as usize;
    let pixel_count = w * h;
    if pixel_count == 0 || out_rgba.len() < pixel_count * 4 {
        return;
    }

    scratch.accum.clear();
    scratch.accum.resize(pixel_count, [0.0; 4]);
    if scratch.mask.len() != pixel_count {
        scratch.mask.resize(pixel_count, 0);
    }

    scratch.drawables.clear();
    scratch
        .drawables
        .extend(meshes.iter().map(DrawableInfo::from_mesh));
    let order = draw_order_indices(&scratch.drawables);

    for mesh_idx in order {
        let mesh = &meshes[mesh_idx];
        let opacity = mesh.opacity();
        if opacity <= 0.001 || mesh.indices().len() < 3 {
            continue;
        }
        let Ok(tex_idx) = usize::try_from(mesh.texture_index()) else {
            continue;
        };
        let Some(texture) = textures.get(tex_idx) else {
            continue;
        };
        if texture.width() == 0 || texture.height() == 0 {
            continue;
        }

        let Some(bounds) = project_mesh(mesh, frame, w, h, &mut scratch.screen_pts) else {
            continue;
        };

        let has_mask = !mesh.masks().is_empty();
        if has_mask {
            rasterize_masks(
                mesh.masks(),
                meshes,
                textures,
                frame,
                w,
                bounds,
                &mut scratch.mask_pts,
                &mut scratch.mask,
            );
        }

        let blend = mesh.blend_mode();
        let inverted_mask = mesh.is_inverted_mask();
        let multiply = mesh.multiply_color();
        let screen = mesh.screen_color();
        let verts = mesh.vertices();

        for tri in mesh.indices().as_chunks::<3>().0 {
            let i0 = usize::from(tri[0]);
            let i1 = usize::from(tri[1]);
            let i2 = usize::from(tri[2]);
            if i0 >= verts.len() || i1 >= verts.len() || i2 >= verts.len() {
                continue;
            }
            let p0 = scratch.screen_pts[i0];
            let p1 = scratch.screen_pts[i1];
            let p2 = scratch.screen_pts[i2];
            let uv0 = verts[i0].uv();
            let uv1 = verts[i1].uv();
            let uv2 = verts[i2].uv();

            rasterize_triangle(
                TriangleDraw {
                    p: [p0, p1, p2],
                    uv: [uv0, uv1, uv2],
                    opacity,
                    multiply,
                    screen,
                    blend,
                    has_mask,
                    inverted_mask,
                },
                texture,
                w,
                h,
                &scratch.mask,
                &mut scratch.accum,
            );
        }
    }

    write_unpremultiplied_rgba(&scratch.accum, &mut out_rgba[..pixel_count * 4]);
}

#[derive(Clone, Copy)]
struct PixelBounds {
    min_x: usize,
    max_x: usize,
    min_y: usize,
    max_y: usize,
}

#[derive(Clone, Copy)]
struct TriangleDraw {
    p: [[f32; 2]; 3],
    uv: [[f32; 2]; 3],
    opacity: f32,
    multiply: [f32; 3],
    screen: [f32; 3],
    blend: Moc3DrawableBlendMode,
    has_mask: bool,
    inverted_mask: bool,
}

fn project_mesh(
    mesh: &Moc3DrawableMesh,
    frame: PortraitFrame,
    width: usize,
    height: usize,
    pts: &mut Vec<[f32; 2]>,
) -> Option<PixelBounds> {
    pts.clear();
    pts.reserve(mesh.vertices().len());
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for v in mesh.vertices() {
        let p = frame.project(v.position());
        min_x = min_x.min(p[0]);
        max_x = max_x.max(p[0]);
        min_y = min_y.min(p[1]);
        max_y = max_y.max(p[1]);
        pts.push(p);
    }
    if max_x < 0.0 || max_y < 0.0 || min_x >= width as f32 || min_y >= height as f32 {
        return None;
    }
    let bx0 = (min_x.floor().max(0.0) as usize).min(width.saturating_sub(1));
    let bx1 = (max_x.ceil().max(0.0) as usize).min(width.saturating_sub(1));
    let by0 = (min_y.floor().max(0.0) as usize).min(height.saturating_sub(1));
    let by1 = (max_y.ceil().max(0.0) as usize).min(height.saturating_sub(1));
    if bx0 > bx1 || by0 > by1 {
        return None;
    }
    Some(PixelBounds {
        min_x: bx0,
        max_x: bx1,
        min_y: by0,
        max_y: by1,
    })
}

#[allow(clippy::too_many_arguments)]
fn rasterize_masks(
    mask_ids: &[i32],
    meshes: &[Moc3DrawableMesh],
    textures: &[DecodedTexture],
    frame: PortraitFrame,
    width: usize,
    bounds: PixelBounds,
    mask_pts: &mut Vec<[f32; 2]>,
    mask_buf: &mut [u8],
) {
    for y in bounds.min_y..=bounds.max_y {
        let row = y * width;
        mask_buf[row + bounds.min_x..=row + bounds.max_x].fill(0);
    }

    for &raw_id in mask_ids {
        let Ok(mask_idx) = usize::try_from(raw_id) else {
            continue;
        };
        let Some(mask_mesh) = meshes.get(mask_idx) else {
            continue;
        };
        if mask_mesh.indices().len() < 3 {
            continue;
        }
        let Ok(tex_idx) = usize::try_from(mask_mesh.texture_index()) else {
            continue;
        };
        let Some(texture) = textures.get(tex_idx) else {
            continue;
        };
        if texture.width() == 0 || texture.height() == 0 {
            continue;
        }
        mask_pts.clear();
        mask_pts.extend(
            mask_mesh
                .vertices()
                .iter()
                .map(|v| frame.project(v.position())),
        );
        let verts = mask_mesh.vertices();

        for tri in mask_mesh.indices().as_chunks::<3>().0 {
            let i0 = usize::from(tri[0]);
            let i1 = usize::from(tri[1]);
            let i2 = usize::from(tri[2]);
            if i0 >= verts.len() || i1 >= verts.len() || i2 >= verts.len() {
                continue;
            }
            rasterize_mask_triangle(
                [mask_pts[i0], mask_pts[i1], mask_pts[i2]],
                [verts[i0].uv(), verts[i1].uv(), verts[i2].uv()],
                texture,
                width,
                bounds,
                mask_buf,
            );
        }
    }
}

fn rasterize_mask_triangle(
    p: [[f32; 2]; 3],
    uv: [[f32; 2]; 3],
    texture: &DecodedTexture,
    width: usize,
    clip: PixelBounds,
    mask_buf: &mut [u8],
) {
    let area = edge_fn(p[0], p[1], p[2]);
    if area.abs() < 1e-5 {
        return;
    }
    let inv_area = 1.0 / area;

    let min_x = p[0][0]
        .min(p[1][0])
        .min(p[2][0])
        .floor()
        .max(clip.min_x as f32) as usize;
    let max_x =
        (p[0][0].max(p[1][0]).max(p[2][0]).ceil() as isize).clamp(0, clip.max_x as isize) as usize;
    let min_y = p[0][1]
        .min(p[1][1])
        .min(p[2][1])
        .floor()
        .max(clip.min_y as f32) as usize;
    let max_y =
        (p[0][1].max(p[1][1]).max(p[2][1]).ceil() as isize).clamp(0, clip.max_y as isize) as usize;
    if min_x > max_x || min_y > max_y {
        return;
    }

    for y in min_y..=max_y {
        let py = y as f32 + 0.5;
        let row = y * width;
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let w0 = edge_fn(p[1], p[2], [px, py]) * inv_area;
            let w1 = edge_fn(p[2], p[0], [px, py]) * inv_area;
            let w2 = 1.0 - w0 - w1;
            if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                continue;
            }
            let u = w0 * uv[0][0] + w1 * uv[1][0] + w2 * uv[2][0];
            let v = w0 * uv[0][1] + w1 * uv[1][1] + w2 * uv[2][1];
            let alpha = (sample_alpha(texture, u, v) * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8;
            let dst = &mut mask_buf[row + x];
            if alpha > *dst {
                *dst = alpha;
            }
        }
    }
}

fn rasterize_triangle(
    draw: TriangleDraw,
    texture: &DecodedTexture,
    width: usize,
    height: usize,
    mask_buf: &[u8],
    accum: &mut [[f32; 4]],
) {
    let p = draw.p;
    let area = edge_fn(p[0], p[1], p[2]);
    if area.abs() < 1e-5 {
        return;
    }
    let inv_area = 1.0 / area;

    let max_w = width.saturating_sub(1) as isize;
    let max_h = height.saturating_sub(1) as isize;
    let min_x = (p[0][0].min(p[1][0]).min(p[2][0]).floor() as isize).clamp(0, max_w) as usize;
    let max_x = (p[0][0].max(p[1][0]).max(p[2][0]).ceil() as isize).clamp(0, max_w) as usize;
    let min_y = (p[0][1].min(p[1][1]).min(p[2][1]).floor() as isize).clamp(0, max_h) as usize;
    let max_y = (p[0][1].max(p[1][1]).max(p[2][1]).ceil() as isize).clamp(0, max_h) as usize;
    if min_x > max_x || min_y > max_y {
        return;
    }

    let uv = draw.uv;
    for y in min_y..=max_y {
        let py = y as f32 + 0.5;
        let row = y * width;
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let w0 = edge_fn(p[1], p[2], [px, py]) * inv_area;
            let w1 = edge_fn(p[2], p[0], [px, py]) * inv_area;
            let w2 = 1.0 - w0 - w1;
            if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                continue;
            }

            let idx = row + x;
            let mask_val = if draw.has_mask {
                let raw = f32::from(mask_buf[idx]) / 255.0;
                if draw.inverted_mask { 1.0 - raw } else { raw }
            } else {
                1.0
            };
            if mask_val <= 0.001 {
                continue;
            }

            let u = w0 * uv[0][0] + w1 * uv[1][0] + w2 * uv[2][0];
            let v = w0 * uv[0][1] + w1 * uv[1][1] + w2 * uv[2][1];
            let sample = sample_bilinear(texture, u, v);
            let src_a = (sample[3] * draw.opacity * mask_val).clamp(0.0, 1.0);
            if src_a <= 0.001 {
                continue;
            }

            // Apply Cubism multiply then screen tint on straight RGB, then premultiply.
            let mut rgb = [
                sample[0] * draw.multiply[0],
                sample[1] * draw.multiply[1],
                sample[2] * draw.multiply[2],
            ];
            for ch in 0..3 {
                rgb[ch] = (rgb[ch] + draw.screen[ch] - rgb[ch] * draw.screen[ch]).clamp(0.0, 1.0);
            }

            let dst = &mut accum[idx];
            match draw.blend {
                Moc3DrawableBlendMode::Normal => {
                    let inv_a = 1.0 - src_a;
                    dst[0] = rgb[0] * src_a + dst[0] * inv_a;
                    dst[1] = rgb[1] * src_a + dst[1] * inv_a;
                    dst[2] = rgb[2] * src_a + dst[2] * inv_a;
                    dst[3] = src_a + dst[3] * inv_a;
                }
                Moc3DrawableBlendMode::Additive => {
                    dst[0] = (dst[0] + rgb[0] * src_a).min(1.0);
                    dst[1] = (dst[1] + rgb[1] * src_a).min(1.0);
                    dst[2] = (dst[2] + rgb[2] * src_a).min(1.0);
                    dst[3] = (dst[3] + src_a * (1.0 - dst[3])).min(1.0);
                }
                Moc3DrawableBlendMode::Multiplicative => {
                    let inv_a = 1.0 - src_a;
                    dst[0] *= rgb[0] * src_a + inv_a;
                    dst[1] *= rgb[1] * src_a + inv_a;
                    dst[2] *= rgb[2] * src_a + inv_a;
                }
            }
        }
    }
}

#[inline]
fn edge_fn(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])
}

#[inline]
fn sample_bilinear(tex: &DecodedTexture, u: f32, v: f32) -> [f32; 4] {
    let w = tex.width() as usize;
    let h = tex.height() as usize;
    let data = tex.rgba();
    let fx = u.clamp(0.0, 1.0) * (w - 1) as f32;
    let fy = v.clamp(0.0, 1.0) * (h - 1) as f32;
    let x0 = fx.floor() as usize;
    let y0 = fy.floor() as usize;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;

    let c00 = premul_texel(read_texel(data, (y0 * w + x0) * 4));
    let c10 = premul_texel(read_texel(data, (y0 * w + x1) * 4));
    let c01 = premul_texel(read_texel(data, (y1 * w + x0) * 4));
    let c11 = premul_texel(read_texel(data, (y1 * w + x1) * 4));

    let inv_tx = 1.0 - tx;
    let inv_ty = 1.0 - ty;
    let w00 = inv_tx * inv_ty;
    let w10 = tx * inv_ty;
    let w01 = inv_tx * ty;
    let w11 = tx * ty;

    let a = c00[3] * w00 + c10[3] * w10 + c01[3] * w01 + c11[3] * w11;
    if a <= 1e-4 {
        return [0.0; 4];
    }
    let inv_a = 1.0 / a;
    [
        ((c00[0] * w00 + c10[0] * w10 + c01[0] * w01 + c11[0] * w11) * inv_a).clamp(0.0, 1.0),
        ((c00[1] * w00 + c10[1] * w10 + c01[1] * w01 + c11[1] * w11) * inv_a).clamp(0.0, 1.0),
        ((c00[2] * w00 + c10[2] * w10 + c01[2] * w01 + c11[2] * w11) * inv_a).clamp(0.0, 1.0),
        a,
    ]
}

#[inline]
fn premul_texel(c: [f32; 4]) -> [f32; 4] {
    [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]]
}

#[inline]
fn sample_alpha(tex: &DecodedTexture, u: f32, v: f32) -> f32 {
    let w = tex.width() as usize;
    let h = tex.height() as usize;
    let x = ((u.clamp(0.0, 1.0) * (w - 1) as f32).round() as usize).min(w - 1);
    let y = ((v.clamp(0.0, 1.0) * (h - 1) as f32).round() as usize).min(h - 1);
    let idx = (y * w + x) * 4 + 3;
    tex.rgba().get(idx).map_or(0.0, |&a| f32::from(a) / 255.0)
}

#[inline]
fn read_texel(data: &[u8], offset: usize) -> [f32; 4] {
    if offset + 3 >= data.len() {
        return [0.0; 4];
    }
    const INV_255: f32 = 1.0 / 255.0;
    [
        f32::from(data[offset]) * INV_255,
        f32::from(data[offset + 1]) * INV_255,
        f32::from(data[offset + 2]) * INV_255,
        f32::from(data[offset + 3]) * INV_255,
    ]
}

fn write_unpremultiplied_rgba(accum: &[[f32; 4]], out_rgba: &mut [u8]) {
    for (px, dst) in accum.iter().zip(out_rgba.as_chunks_mut::<4>().0) {
        let a = px[3].clamp(0.0, 1.0);
        if a <= 1e-4 {
            *dst = [0, 0, 0, 0];
        } else {
            let inv_a = 1.0 / a;
            dst[0] = ((px[0] * inv_a).clamp(0.0, 1.0) * 255.0).round() as u8;
            dst[1] = ((px[1] * inv_a).clamp(0.0, 1.0) * 255.0).round() as u8;
            dst[2] = ((px[2] * inv_a).clamp(0.0, 1.0) * 255.0).round() as u8;
            dst[3] = (a * 255.0).round() as u8;
        }
    }
}

fn visible_bounds(meshes: &[Moc3DrawableMesh], reverse_y: bool) -> Option<(f32, f32, f32, f32)> {
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut found = false;

    for mesh in meshes {
        if mesh.opacity() <= 0.01 || mesh.indices().is_empty() {
            continue;
        }
        for v in mesh.vertices() {
            let p = v.position();
            let y_up = if reverse_y { -p[1] } else { p[1] };
            min_x = min_x.min(p[0]);
            max_x = max_x.max(p[0]);
            min_y = min_y.min(y_up);
            max_y = max_y.max(y_up);
            found = true;
        }
    }
    found.then_some((min_x, max_x, min_y, max_y))
}
