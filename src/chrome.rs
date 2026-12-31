//! Frame shared by all windows: resizing (blinking border line + round handle), thin title bar, size memory

use eframe::egui::{self, Color32, Id, Stroke, Vec2};

/// Resize by the four edges and corners. Hovering an edge makes it blink slowly and shows a round handle.
/// head_h: the side edges are not grabbed within this height (title bar buttons and dragging keep working).
/// allow_y: false = no vertical resizing (folded board)
pub fn edge_resize(ui: &egui::Ui, key: Id, head_h: f32, allow_y: bool) {
    let ctx = ui.ctx().clone();
    let full = ctx.content_rect();
    const BAND: f32 = 6.0;
    const TOP_BAND: f32 = 4.0;
    const CORNER: f32 = 18.0;
    let head_h = head_h.min(full.height());
    let side_at = |q: egui::Pos2| -> (i32, i32) {
        if !full.contains(q) {
            return (0, 0);
        }
        let (mut kx, mut ky) = (0, 0);
        if allow_y {
            if q.y < full.top() + TOP_BAND {
                ky = -1;
            } else if q.y > full.bottom() - BAND {
                ky = 1;
            }
        }
        if q.y >= full.top() + head_h || ky != 0 || !allow_y {
            if q.x < full.left() + BAND {
                kx = -1;
            } else if q.x > full.right() - BAND {
                kx = 1;
            }
        }
        if allow_y {
            if kx != 0 && ky == 0 && q.y > full.bottom() - CORNER {
                ky = 1;
            }
            if ky != 0 && kx == 0 {
                if q.x < full.left() + CORNER {
                    kx = -1;
                } else if q.x > full.right() - CORNER {
                    kx = 1;
                }
            }
        }
        (kx, ky)
    };
    let hover = ctx.input(|i| i.pointer.hover_pos());
    let side = hover.map(side_at).unwrap_or((0, 0));
    if side == (0, 0) {
        return;
    }
    // Keep other widgets from receiving clicks on this strip
    let band = egui::Rect::from_center_size(hover.unwrap_or(full.center()), Vec2::splat(2.0));
    let r = ui.interact(band, key.with("edge_grip"), egui::Sense::click_and_drag());
    use egui::{CursorIcon as C, ResizeDirection as D};
    let (cur, dir) = match side {
        (-1, -1) => (C::ResizeNwSe, D::NorthWest),
        (1, 1) => (C::ResizeNwSe, D::SouthEast),
        (1, -1) => (C::ResizeNeSw, D::NorthEast),
        (-1, 1) => (C::ResizeNeSw, D::SouthWest),
        (-1, 0) => (C::ResizeWest, D::West),
        (1, 0) => (C::ResizeEast, D::East),
        (0, -1) => (C::ResizeNorth, D::North),
        _ => (C::ResizeSouth, D::South),
    };
    ctx.set_cursor_icon(cur);
    if ctx.input(|i| i.pointer.primary_pressed()) && r.contains_pointer() {
        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
    }
    // Blinking line + round handle
    let t = ctx.input(|i| i.time) as f32;
    let blink = 0.5 - 0.5 * (t / 1.6 * std::f32::consts::TAU).cos();
    let base = Color32::from_rgb(40, 120, 230);
    let lc = base.gamma_multiply(0.35 + 0.6 * blink);
    let pt = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, key.with("edge_fx")));
    let w = 3.0;
    match side.0 {
        -1 => { pt.rect_filled(egui::Rect::from_min_size(full.min, Vec2::new(w, full.height())), 0.0, lc); }
        1 => { pt.rect_filled(egui::Rect::from_min_size(egui::pos2(full.right() - w, full.top()), Vec2::new(w, full.height())), 0.0, lc); }
        _ => {}
    }
    match side.1 {
        -1 => { pt.rect_filled(egui::Rect::from_min_size(full.min, Vec2::new(full.width(), w)), 0.0, lc); }
        1 => { pt.rect_filled(egui::Rect::from_min_size(egui::pos2(full.left(), full.bottom() - w), Vec2::new(full.width(), w)), 0.0, lc); }
        _ => {}
    }
    // Handle ring: nothing can be drawn outside the window, so small and just inside the border
    let ax = match side.0 {
        -1 => full.left() + 5.0,
        1 => full.right() - 5.0,
        _ => full.center().x,
    };
    let ay = match side.1 {
        -1 => full.top() + 5.0,
        1 => full.bottom() - 5.0,
        _ => full.center().y,
    };
    let a = egui::pos2(ax, ay);
    let rr = 3.2;
    pt.circle_stroke(a, rr, Stroke::new(3.0, Color32::from_black_alpha(64)));
    pt.circle_stroke(a, rr, Stroke::new(1.8, base.lerp_to_gamma(Color32::from_rgb(150, 200, 255), blink)));
    ctx.request_repaint_after(std::time::Duration::from_millis(33));
}

/// Height of the thin title bar
pub const TITLE_H: f32 = 26.0;

/// Thin title bar of a borderless window: title, drag to move, ✕ on the right. Returns true when ✕ is clicked
pub fn title_bar(ui: &mut egui::Ui, key: Id, title: &str, bg: Color32, ink: Color32) -> bool {
    let mut close = false;
    egui::Panel::top(key.with("title_bar"))
        .exact_size(TITLE_H)
        .frame(egui::Frame::new().fill(bg).inner_margin(egui::Margin { left: 10, right: 4, top: 0, bottom: 0 }))
        .show_separator_line(false)
        .show(ui, |ui| {
            let bar = ui.max_rect();
            let drag = ui.interact(bar, key.with("title_drag"), egui::Sense::click_and_drag());
            if drag.drag_started() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            // Double click on the title bar = maximize/restore
            if drag.double_clicked() {
                let maxed = ui.ctx().input(|i| i.viewport().maximized).unwrap_or(false);
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maxed));
            }
            ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, ink.gamma_multiply(0.18)));
            ui.horizontal_centered(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(22.0, 20.0), egui::Sense::click());
                    let hot = resp.hovered();
                    if hot {
                        ui.painter().rect_filled(r, 4.0, Color32::from_rgba_unmultiplied(150, 60, 60, 40));
                    }
                    // Drawn by hand because the font may lack ✕
                    let c = r.center();
                    let k = 4.0;
                    let col = if hot { Color32::from_rgb(150, 60, 60) } else { ink.gamma_multiply(0.7) };
                    ui.painter().line_segment([c + Vec2::new(-k, -k), c + Vec2::new(k, k)], Stroke::new(1.4, col));
                    ui.painter().line_segment([c + Vec2::new(-k, k), c + Vec2::new(k, -k)], Stroke::new(1.4, col));
                    if resp.clicked() {
                        close = true;
                    }
                    // The title goes in the space left of ✕ (ellipsis if long)
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(egui::Label::new(egui::RichText::new(title).size(12.5).color(ink)).selectable(false).truncate());
                    });
                });
            });
        });
    close
}

/// Remember the window size if it changed. true if changed (needs saving)
pub fn track_size(ctx: &egui::Context, sizes: &mut std::collections::BTreeMap<String, [f32; 2]>, key: &str) -> bool {
    let ir = ctx.input(|i| i.viewport().inner_rect);
    let Some(r) = ir else { return false };
    let now = [r.width().round(), r.height().round()];
    if now[0] < 50.0 || now[1] < 50.0 {
        return false;
    }
    match sizes.get(key) {
        Some(old) if (old[0] - now[0]).abs() < 1.0 && (old[1] - now[1]).abs() < 1.0 => false,
        _ => {
            sizes.insert(key.to_string(), now);
            true
        }
    }
}

/// Remembered size (or the default)
pub fn size_of(sizes: &std::collections::BTreeMap<String, [f32; 2]>, key: &str, default: [f32; 2]) -> [f32; 2] {
    sizes.get(key).copied().unwrap_or(default)
}

/// Size for first showing a window: remembered or default, limited to the screen
pub fn first_size(ctx: &egui::Context, sizes: &std::collections::BTreeMap<String, [f32; 2]>, key: &str, default: [f32; 2]) -> [f32; 2] {
    let s = size_of(sizes, key, default);
    match ctx.input(|i| i.viewport().monitor_size) {
        Some(m) if m.x > 200.0 && m.y > 200.0 => [s[0].min(m.x), s[1].min(m.y - 48.0)],
        _ => s,
    }
}

/// Content of a small fixed-size window. Returns the window size that shows everything (apply it next frame).
/// The window widens when the content does (language, text length) and scrolls when taller than the screen.
/// min_w: minimum width, above: height of the title bar above the content
pub fn fit_body(ui: &mut egui::Ui, min_w: f32, above: f32, add: impl FnOnce(&mut egui::Ui)) -> Vec2 {
    let win = ui.ctx().content_rect();
    let out = ui.max_rect();
    // Margin between the window border and the content
    let (px, py) = (win.width() - out.width(), win.height() - above - out.height());
    let used = egui::ScrollArea::vertical().show(ui, |ui| ui.scope(add).response.rect.size()).inner;
    let mut want = Vec2::new((used.x + px).max(min_w), used.y + py + above);
    if let Some(m) = ui.ctx().input(|i| i.viewport().monitor_size) {
        want = want.min(m - Vec2::new(8.0, 48.0));
    }
    want.ceil()
}
