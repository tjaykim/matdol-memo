//! Look of the 'capture collection' note: its own dark gradient background, a row of thumbnails, a broken-file picture.
//! Thumbnails are made by one background worker (so reading large images or videos does not freeze the UI)

use crate::model::Attachment;
use eframe::egui::{self, Color32, Stroke, Vec2};
use std::collections::HashMap;
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Height of a thumbnail cell
pub const TILE_H: f32 = 62.0;
/// Text/button color on the dark background
pub const INK: Color32 = Color32::from_rgb(240, 240, 248);
pub const INK_WEAK: Color32 = Color32::from_rgb(178, 180, 200);

// ---- Background

/// A stable 'random' value (0..1) derived from the note id: each board gets a different color that survives restarts
fn rnd(seed: u64, k: u64) -> f32 {
    let mut z = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(k.wrapping_mul(0xD1B5_4A32_D192_ED03)).wrapping_add(0x1234_5678_9ABC_DEF1);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

/// Corner colors (top left, top right, bottom left, bottom right). Brightness is kept low so white text is readable
fn corners(seed: u64) -> [Color32; 4] {
    let h0 = rnd(seed, 0);
    std::array::from_fn(|i| {
        let k = i as u64;
        let h = (h0 + i as f32 * (0.10 + 0.10 * rnd(seed, 10 + k))).fract();
        let s = 0.55 + 0.25 * rnd(seed, 20 + k);
        let v = 0.24 + 0.18 * rnd(seed, 30 + k);
        egui::ecolor::Hsva::new(h, s, v * v, 1.0).into()
    })
}

/// Where a single color is needed (tags, circles of folded boards, ...)
pub fn solid(seed: u64) -> Color32 {
    let c = corners(seed);
    c[0].lerp_to_gamma(c[3], 0.5)
}

/// Gradient over the whole note area
pub fn gradient(r: egui::Rect, seed: u64) -> egui::Shape {
    const N: usize = 12;
    let c = corners(seed);
    let q = r.shrink(1.0);
    let mut mesh = egui::Mesh::default();
    for j in 0..=N {
        for i in 0..=N {
            let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
            let col = c[0].lerp_to_gamma(c[1], u).lerp_to_gamma(c[2].lerp_to_gamma(c[3], u), v);
            mesh.colored_vertex(egui::pos2(q.left() + q.width() * u, q.top() + q.height() * v), col);
        }
    }
    let w = (N + 1) as u32;
    for j in 0..N as u32 {
        for i in 0..N as u32 {
            let v = j * w + i;
            mesh.add_triangle(v, v + 1, v + w + 1);
            mesh.add_triangle(v, v + w + 1, v + w);
        }
    }
    egui::Shape::Vec(vec![egui::Shape::rect_filled(r, 4.0, solid(seed)), egui::Shape::mesh(mesh)])
}

// ---- Thumbnails

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Image,
    Gif,
    Video,
    Other,
}

pub fn kind_of(path: &str) -> Kind {
    let ext = std::path::Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "bmp" => Kind::Image,
        "gif" => Kind::Gif,
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "wmv" | "m4v" => Kind::Video,
        _ => Kind::Other,
    }
}

#[derive(Clone)]
pub enum Thumb {
    Loading,
    Ready(egui::TextureHandle),
    /// The file exists but no image can be extracted
    Plain,
    /// The file is missing (deleted or moved from outside)
    Broken,
}

struct Slot {
    thumb: Thumb,
    checked: Instant,
}

type Map = HashMap<String, Slot>;

fn slots() -> &'static Mutex<Map> {
    static S: OnceLock<Mutex<Map>> = OnceLock::new();
    S.get_or_init(Default::default)
}

/// Extract a small image from a file (called only on the worker thread)
fn load(path: &str) -> Option<image::RgbaImage> {
    let im = match kind_of(path) {
        Kind::Image | Kind::Gif => image::open(path).ok()?,
        Kind::Video => match image::open(crate::model::thumb_file(path)) {
            Ok(im) => im,
            Err(_) => image::DynamicImage::ImageRgba8(crate::videorec::first_frame(std::path::Path::new(path))?),
        },
        Kind::Other => return None,
    };
    Some(if im.width() > 480 || im.height() > 360 { im.thumbnail(480, 360).to_rgba8() } else { im.to_rgba8() })
}

fn ask(ctx: &egui::Context, path: &str) {
    static TX: OnceLock<Mutex<mpsc::Sender<(egui::Context, String)>>> = OnceLock::new();
    let tx = TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<(egui::Context, String)>();
        std::thread::spawn(move || {
            for (ctx, path) in rx {
                let thumb = match load(&path) {
                    Some(im) => {
                        let ci = egui::ColorImage::from_rgba_unmultiplied([im.width() as usize, im.height() as usize], im.as_raw());
                        Thumb::Ready(ctx.load_texture(format!("thumb:{path}"), ci, egui::TextureOptions::LINEAR))
                    }
                    None => Thumb::Plain,
                };
                if let Ok(mut g) = slots().lock() {
                    // Leave it if the file was deleted while reading
                    if let Some(s) = g.get_mut(&path).filter(|s| matches!(s.thumb, Thumb::Loading)) {
                        s.thumb = thumb;
                    }
                }
                ctx.request_repaint();
            }
        });
        Mutex::new(tx)
    });
    if let Ok(tx) = tx.lock() {
        let _ = tx.send((ctx.clone(), path.to_string()));
    }
}

/// Thumbnail of an attachment. Whether the file still exists is rechecked only every 2 seconds
pub fn thumb(ctx: &egui::Context, path: &str) -> Thumb {
    let Ok(mut g) = slots().lock() else { return Thumb::Plain };
    let now = Instant::now();
    if let Some(s) = g.get_mut(path) {
        if now.duration_since(s.checked) < Duration::from_secs(2) {
            return s.thumb.clone();
        }
        s.checked = now;
        let here = std::path::Path::new(path).exists();
        match (here, matches!(s.thumb, Thumb::Broken)) {
            (true, false) => return s.thumb.clone(),
            (false, _) => {
                s.thumb = Thumb::Broken;
                return Thumb::Broken;
            }
            (true, true) => {} // The file came back: read it again
        }
    } else if !std::path::Path::new(path).exists() {
        g.insert(path.to_string(), Slot { thumb: Thumb::Broken, checked: now });
        return Thumb::Broken;
    }
    g.insert(path.to_string(), Slot { thumb: Thumb::Loading, checked: now });
    drop(g);
    ask(ctx, path);
    Thumb::Loading
}

/// Forget the thumbnail of a deleted file
pub fn forget(path: &str) {
    if let Ok(mut g) = slots().lock() {
        g.remove(path);
    }
}

/// Thumbnail cell size: fixed height, width by aspect ratio (neither too narrow nor too wide)
fn tile_size(t: &Thumb) -> Vec2 {
    let w = match t {
        Thumb::Ready(tex) => {
            let s = tex.size_vec2();
            (TILE_H * s.x / s.y.max(1.0)).clamp(TILE_H * 0.6, TILE_H * 2.2)
        }
        _ => TILE_H * 1.3,
    };
    Vec2::new(w.round(), TILE_H)
}

/// Draw one attachment as a thumbnail without text
pub fn tile(ui: &mut egui::Ui, a: &Attachment, sense: egui::Sense) -> egui::Response {
    let t = thumb(ui.ctx(), &a.path);
    let (r, resp) = ui.allocate_exact_size(tile_size(&t), sense);
    if !ui.is_rect_visible(r) {
        return resp;
    }
    let p = ui.painter();
    p.rect_filled(r, 3.0, Color32::from_black_alpha(110));
    let kind = kind_of(&a.path);
    match &t {
        Thumb::Ready(tex) => {
            let s = tex.size_vec2();
            let k = (r.width() / s.x).min(r.height() / s.y);
            let ir = egui::Rect::from_center_size(r.center(), s * k);
            p.image(tex.id(), ir, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
        Thumb::Broken => broken(p, r),
        Thumb::Plain if kind == Kind::Other => sheet(p, r, INK_WEAK),
        _ => {}
    }
    if !matches!(t, Thumb::Broken) {
        match kind {
            Kind::Video => play(p, r, true),
            Kind::Gif => play(p, r, false),
            _ => {}
        }
    }
    let edge = if resp.hovered() { Stroke::new(2.0, Color32::from_rgb(120, 180, 255)) } else { Stroke::new(1.0, Color32::from_white_alpha(70)) };
    p.rect_stroke(r, 3.0, edge, egui::StrokeKind::Inside);
    resp
}

/// Play mark: video = large circle in the center, GIF = small circle at the bottom right
fn play(p: &egui::Painter, r: egui::Rect, video: bool) {
    let (c, rad) = if video { (r.center(), 13.0) } else { (r.right_bottom() - Vec2::splat(11.0), 7.5) };
    p.circle(c, rad, Color32::from_black_alpha(150), Stroke::new(1.3, Color32::from_white_alpha(230)));
    let k = rad * 0.5;
    p.add(egui::Shape::convex_polygon(vec![c + Vec2::new(-k * 0.7, -k), c + Vec2::new(k * 1.1, 0.0), c + Vec2::new(-k * 0.7, k)], Color32::WHITE, Stroke::NONE));
}

/// Paper with a folded corner (files without an extractable image)
fn sheet(p: &egui::Painter, r: egui::Rect, col: Color32) {
    let q = egui::Rect::from_center_size(r.center(), Vec2::new(26.0, 34.0));
    let f = 8.0;
    let s = Stroke::new(1.6, col);
    p.add(egui::Shape::closed_line(vec![q.left_top(), egui::pos2(q.right() - f, q.top()), egui::pos2(q.right(), q.top() + f), q.right_bottom(), q.left_bottom()], s));
    p.add(egui::Shape::line(vec![egui::pos2(q.right() - f, q.top()), egui::pos2(q.right() - f, q.top() + f), egui::pos2(q.right(), q.top() + f)], s));
}

/// Broken image: a photo split by a lightning-shaped crack + a reddish border
fn broken(p: &egui::Painter, r: egui::Rect) {
    let q = egui::Rect::from_center_size(r.center(), Vec2::new(44.0, 34.0));
    let col = Color32::from_rgb(255, 138, 128);
    let s = Stroke::new(1.8, col);
    let at = |x: f32, y: f32, dx: f32| egui::pos2(q.left() + q.width() * x + dx, q.top() + q.height() * y);
    let crack = [(0.56, 0.0), (0.44, 0.32), (0.60, 0.58), (0.46, 1.0)];
    for (side, dx) in [(0.0, -2.5), (1.0, 2.5)] {
        let mut v = vec![at(side, 0.0, dx)];
        v.extend(crack.iter().map(|(x, y)| at(*x, *y, dx)));
        v.push(at(side, 1.0, dx));
        p.add(egui::Shape::closed_line(v, s));
    }
    p.circle_stroke(at(0.2, 0.3, -2.5), 3.0, Stroke::new(1.5, col));
    p.add(egui::Shape::line(vec![at(0.08, 0.84, -2.5), at(0.26, 0.56, -2.5), at(0.4, 0.84, -2.5)], s));
    p.add(egui::Shape::line(vec![at(0.62, 0.84, 2.5), at(0.78, 0.5, 2.5), at(0.92, 0.84, 2.5)], s));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_is_always_dark_and_stable() {
        for id in 0..500u64 {
            assert_eq!(corners(id), corners(id));
            for c in corners(id) {
                // Contrast with white text: even the brightest channel stays below half
                assert!(c.r().max(c.g()).max(c.b()) < 128, "{id}: {c:?}");
            }
        }
        assert_ne!(solid(67), solid(68));
    }

    #[test]
    fn thumbs_from_png_gif_and_video() {
        let dir = std::env::temp_dir().join(format!("matdol-thumb-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let im = image::RgbaImage::from_pixel(640, 360, image::Rgba([200, 30, 30, 255]));
        let png = dir.join("img1_x.png");
        im.save(&png).unwrap();
        assert_eq!(load(&png.to_string_lossy()).unwrap().dimensions(), (480, 270));
        let gif = dir.join("gif1_x.gif");
        im.save(&gif).unwrap();
        assert!(load(&gif.to_string_lossy()).unwrap().get_pixel(5, 5)[0] > 150);
        if crate::videorec::available() {
            let mp4 = dir.join("vid1_x.mp4");
            let mut w = crate::videorec::Writer::new(&mp4, 640, 360, 10).unwrap();
            w.frame(&im, 5).unwrap();
            w.finish().unwrap();
            assert!(load(&mp4.to_string_lossy()).unwrap().get_pixel(5, 5)[0] > 150);
        }
        assert!(load(&dir.join("none.png").to_string_lossy()).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
