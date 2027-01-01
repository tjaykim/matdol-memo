//! Tests that no text is cut off in any window.
//! Draws every window in every language without a screen and checks for text leaving its window or cell, or overlapping.
//! Add new windows and items here too: cargo test cut_
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Hover all over the board and small windows and check that tooltips are not cut off by the window
#[test]
fn cut_tooltips() {
    let mut a = Audit::new();
    let ctx = a.ctx.clone();
    ctx.global_style_mut(|s| {
        s.interaction.tooltip_delay = 0.0;
        s.interaction.show_tooltips_only_when_still = false;
    });
    ctx.add_plugin(SelWatch(Default::default()));
    for lang in ["ko", "en", "es", "ru", "th", "ar"] {
        crate::i18n::set_lang(lang);
        crate::fonts::ensure_lang(&ctx, lang);
        let (mut app, p, m) = app(&ctx);
        app.db.projects.truncate(1);
        app.db.memo_mut(m).unwrap().docked = true;
        let mut acts = vec![];
        for w in [300.0, 200.0] {
            app.db.project_mut(p).unwrap().size = Some([w, 300.0]);
            for y in [14.0, 60.0, 290.0] {
                for k in 0..(w as usize / 12) {
                    a.screen.borrow_mut().pointer = Some(egui::pos2(6.0 + k as f32 * 12.0, y));
                    a.check(&format!("board tooltip {k},{y}"), y < 100.0, None, |c| app.project_windows(c, &mut acts));
                }
            }
        }
    }
    crate::i18n::set_lang("ko");
    let mut bad = a.bad.clone();
    // Board text itself is scrolled or shortened, so only look at cut-off tooltips (text floating in the middle layer)
    bad.retain(|b| b.contains("cut off") && !b.contains(LONG));
    bad.dedup();
    assert!(bad.is_empty(), "{} tooltips cut off:\n{}", bad.len(), bad.join("\n"));
}

/// Common laptop screen size
const MONITOR: Vec2 = Vec2::new(1366.0, 768.0);

#[derive(Default)]
struct Screen {
    /// Current size per window (follows changes made by the program)
    sizes: HashMap<egui::ViewportId, Vec2>,
    /// Windows drawn this frame: (size, shapes)
    shown: Vec<(Vec2, Vec<egui::epaint::ClippedShape>)>,
    /// Size the user shrank the window to
    forced: Option<Vec2>,
    monitor: Vec2,
    pointer: Option<egui::Pos2>,
}

fn texts(clip: egui::Rect, s: &egui::Shape, out: &mut Vec<(egui::Rect, egui::Rect, String, bool)>) {
    match s {
        egui::Shape::Vec(v) => v.iter().for_each(|s| texts(clip, s, out)),
        egui::Shape::Text(t) if !t.galley.text().trim().is_empty() => {
            // Check wrapped text line by line (a second line below the preceding button is not an overlap)
            for row in &t.galley.rows {
                let r = row.row.visuals.mesh_bounds.translate(row.pos.to_vec2() + t.pos.to_vec2());
                if r.is_positive() {
                    out.push((clip, r, t.galley.text().replace('\n', "⏎"), t.galley.elided));
                }
            }
        }
        _ => {}
    }
}

/// Records horizontally scrolling areas (text inside is not counted as cut off when the user shrank the window)
pub fn note_scroll(ctx: &egui::Context, r: egui::Rect) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<egui::Rect>>(Id::new("cut_scrolls")).push(r));
}

struct Audit {
    ctx: egui::Context,
    screen: Rc<RefCell<Screen>>,
    bad: Vec<String>,
}

impl Audit {
    fn new() -> Self {
        let ctx = egui::Context::default();
        crate::setup_fonts(&ctx);
        ctx.set_visuals(egui::Visuals::light());
        ctx.set_embed_viewports(false);
        let screen = Rc::new(RefCell::new(Screen { monitor: MONITOR, ..Default::default() }));
        let sc = screen.clone();
        egui::Context::set_immediate_viewport_renderer(move |ctx, mut vp| {
            let id = vp.ids.this;
            let size = {
                let mut s = sc.borrow_mut();
                let want = vp.builder.inner_size.unwrap_or(Vec2::splat(100.0));
                let resizable = vp.builder.resizable != Some(false);
                let forced = s.forced.filter(|_| resizable);
                let min = vp.builder.min_inner_size.unwrap_or(Vec2::ZERO);
                let known = *s.sizes.entry(id).or_insert(want);
                // Fixed-size windows follow the size set by the program
                let z = forced.unwrap_or(if resizable { known } else { want }).max(min);
                s.sizes.insert(id, z);
                z
            };
            let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            let mut input = egui::RawInput { viewport_id: id, screen_rect: Some(rect), focused: true, ..Default::default() };
            let info = egui::ViewportInfo { inner_rect: Some(rect), outer_rect: Some(rect), monitor_size: Some(sc.borrow().monitor), focused: Some(true), native_pixels_per_point: Some(1.0), ..Default::default() };
            input.viewports = std::iter::once((id, info)).collect();
            if let Some(p) = sc.borrow().pointer {
                input.events.push(egui::Event::PointerMoved(p));
            }
            let mut out = ctx.run_ui(input, |ui| (vp.viewport_ui_cb)(ui));
            out.textures_delta.clear();
            sc.borrow_mut().shown.push((size, out.shapes));
        });
        Audit { ctx, screen, bad: vec![] }
    }

    /// Draw a window a few times until its size settles, then inspect the last frame. scrolls: ignore vertical clipping in scrolling windows
    fn check(&mut self, name: &str, scrolls: bool, forced: Option<Vec2>, mut draw: impl FnMut(&egui::Context)) -> Vec2 {
        let lang = crate::i18n::lang();
        {
            let mut s = self.screen.borrow_mut();
            s.sizes.clear();
            s.forced = forced;
        }
        for _ in 0..6 {
            self.ctx.data_mut(|d| d.remove::<Vec<egui::Rect>>(Id::new("cut_scrolls")));
            self.screen.borrow_mut().shown.clear();
            let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::splat(1.0))), ..Default::default() };
            let info = egui::ViewportInfo { monitor_size: Some(MONITOR), ..Default::default() };
            input.viewports = std::iter::once((egui::ViewportId::ROOT, info)).collect();
            let ctx = self.ctx.clone();
            self.ctx.run_ui(input, |_| draw(&ctx)).textures_delta.clear();
        }
        let shown = std::mem::take(&mut self.screen.borrow_mut().shown);
        assert!(!shown.is_empty(), "{name}: window did not appear");
        let mut last = Vec2::ZERO;
        for (size, shapes) in shown {
            last = size;
            let mut found = vec![];
            for cs in &shapes {
                texts(cs.clip_rect, &cs.shape, &mut found);
            }
            let win = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            // Long names in input boxes scroll with the cursor, so they are fine
            let in_field = |clip: &egui::Rect, t: &str| t.contains(LONG) && clip.right() < win.right() - 6.0;
            let rolls: Vec<egui::Rect> = if forced.is_some() { self.ctx.data(|d| d.get_temp(Id::new("cut_scrolls"))).unwrap_or_default() } else { vec![] };
            let mut say = |what: &str, t: &str| {
                let t: String = t.chars().take(60).collect();
                self.bad.push(format!("[{lang:?}] {name} {}x{}: {what}: {t}", size.x, size.y));
            };
            if size.x > MONITOR.x || size.y > MONITOR.y {
                say("window larger than the screen", "");
            }
            for (clip, r, t, elided) in &found {
                let c = clip.intersect(win);
                if (r.right() > c.right() + 1.0 || r.left() < c.left() - 1.0) && !in_field(clip, t) && !(name.ends_with("map") && clip.top() > 80.0) && !rolls.iter().any(|s| s.x_range().expand(6.0).contains(clip.left()) && s.x_range().expand(6.0).contains(clip.right())) {
                    say(&format!("cut off sideways ({:.0} > {:.0})", r.right(), c.right()), t);
                }
                if !scrolls && (r.bottom() > c.bottom() + 1.0 || r.top() < c.top() - 1.0) {
                    say(&format!("cut off vertically ({:.0} > {:.0})", r.bottom(), c.bottom()), t);
                }
                if *elided && !t.contains(LONG) {
                    say("shortened with an ellipsis", t);
                }
            }
            for (i, (ca, a, ta, _)) in found.iter().enumerate() {
                for (cb, b, tb, _) in &found[i + 1..] {
                    let x = a.intersect(*ca).intersect(b.intersect(*cb));
                    if x.width() > 3.0 && x.height() > 5.0 {
                        say("texts overlap", &format!("{ta} / {tb}"));
                    }
                }
            }
        }
        last
    }
}

const LONG: &str = "아주 긴 이름을 붙인 메모판과 메모 Quarterly planning notes for the whole team";

fn app(ctx: &egui::Context) -> (MemoApp, u64, u64) {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut db = Db::default();
    db.settings.gif.last_rect = Some([0, 0, 3840, 2160]);
    db.settings.zoom = 1.0;
    let p = db.add_project(LONG);
    for i in 0..9 {
        db.add_project(&if i % 2 == 0 { format!("board {i}") } else { format!("{i} {LONG}") });
    }
    for n in ["설계", "구현 implementation", LONG] {
        let g = db.add_group(p, n);
        let g = db.project_mut(p).unwrap().groups.iter_mut().find(|x| x.id == g).unwrap();
        g.start = NaiveDate::from_ymd_opt(2026, 12, 1);
        g.end = NaiveDate::from_ymd_opt(2026, 12, 20);
    }
    let gid = db.project(p).unwrap().groups[2].id;
    let m = db.add_memo(p, None);
    let kid = db.add_memo(p, Some(m));
    for id in [m, kid] {
        let x = db.memo_mut(id).unwrap();
        x.title = LONG.into();
        x.body = "본문 body".into();
        x.group = Some(gid);
        x.attachments = (1..4).map(|i| Attachment { label: format!("img{i}"), path: format!("/tmp/none/img{i}_20261230_101010.png"), orig_name: format!("img{i}_20261230_101010.png"), linked: false }).collect();
    }
    db.memo_mut(kid).unwrap().parent = Some(m);
    (MemoApp::new(db, Tray { rx, tx, ok: true }, ctx), p, m)
}

// One run per language (a loaded font stays in front), split in four to run in parallel
#[test]
fn cut_text_in_every_window_1() {
    every_window(&crate::i18n::LANGS[..4]);
}

#[test]
fn cut_text_in_every_window_2() {
    every_window(&crate::i18n::LANGS[4..8]);
}

#[test]
fn cut_text_in_every_window_3() {
    every_window(&crate::i18n::LANGS[8..12]);
}

#[test]
fn cut_text_in_every_window_4() {
    every_window(&crate::i18n::LANGS[12..]);
}

fn every_window(langs: &[(&str, &str)]) {
    let mut bad = vec![];
    for (lang, _) in langs {
        bad.extend(windows_in(lang));
    }
    crate::i18n::set_lang("ko");
    assert!(bad.is_empty(), "{} texts cut off or overlapping:\n{}", bad.len(), bad.join("\n"));
}

fn windows_in(lang: &str) -> Vec<String> {
    let mut a = Audit::new();
    let ctx = a.ctx.clone();
    {
        crate::i18n::set_lang(lang);
        crate::fonts::ensure_lang(&ctx, lang);

        for mp4 in [false, true] {
            let (mut app, p, _) = app(&ctx);
            app.db.settings.gif.mp4 = mp4;
            app.gif_setup = Some(CapTarget::NewIn(p));
            a.check(&format!("recording settings mp4={mp4}"), false, None, |c| app.gif_setup_window(c));
        }
        for last in [false, true] {
            let (mut app, p, _) = app(&ctx);
            if last {
                app.db.settings.last_capture = Some(CaptureSpec { region: true, rect: [0, 0, 3840, 2160], delay: 0 });
                app.db.settings.capture_area = 2;
            }
            app.cap_setup = Some(CapTarget::NewIn(p));
            a.check(&format!("capture settings last={last}"), false, None, |c| app.capture_setup_window(c));
        }
        {
            let (mut app, p, _) = app(&ctx);
            let now = Instant::now();
            let far = now + std::time::Duration::from_secs(30);
            app.gif_rec = Some(GifRec { target: CapTarget::NewIn(p), rect: None, fps: 10, end: far, start: now, next: far, frames: 0, mp4: true, tx: Some(std::sync::mpsc::channel().0), worker: None });
            a.check("recording indicator", false, None, |c| app.gif_tick(c));
        }
        for boards in [0, 1, 9] {
            let (mut app, _, m) = app(&ctx);
            app.db.projects.truncate(1 + boards);
            app.transfer = Some(TransferDlg { memo: m, target: None, with_children: true });
            a.check(&format!("move or copy {boards}"), boards == 9, None, |c| app.transfer_window(c));
        }
        for (err, title) in [(false, "가"), (true, "W")] {
            let (mut app, _, m) = app(&ctx);
            app.db.memo_mut(m).unwrap().title = title.into();
            app.ask_pw(m, false);
            app.pw_prompt.as_mut().unwrap().err = err;
            a.check("unlock", false, None, |c| app.pw_window(c));
        }
        for k in 0..6 {
            let (mut app, p, m) = app(&ctx);
            app.confirm = Some(match k {
                0 => Confirm::PurgeMemo(m),
                1 => Confirm::PurgeProject(p),
                2 => {
                    app.db.memo_mut(m).unwrap().trashed = Some(Local::now());
                    Confirm::EmptyTrash
                }
                3 => Confirm::RemoveAtt(m, 0),
                4 => Confirm::ClearCaptures(m),
                _ => {
                    app.db.memo_mut(m).unwrap().attachments[0].linked = true;
                    Confirm::RemoveAtt(m, 0)
                }
            });
            a.check(&format!("confirm {k}"), false, None, |c| app.confirm_modal(c));
        }
        for n in [1, 4] {
            let (mut app, ..) = app(&ctx);
            app.clip_helper = Some(ClipHelper { text: "x".into(), images: (0..n).map(|i| (format!("img{}", i + 10), String::new())).collect(), done: vec![0, 1], at: Instant::now(), pos: egui::pos2(10.0, 10.0), seq: 1 });
            a.check(&format!("copy helper {n}"), false, None, |c| app.clip_helper_window(c));
        }
        for (k, small) in [(0, None), (1, None), (2, None), (3, None), (3, Some(Vec2::splat(10.0)))] {
            let (mut app, _, m) = app(&ctx);
            app.memo_settings.insert(m);
            let x = app.db.memo_mut(m).unwrap();
            if k > 0 {
                x.mode = ViewMode::Locked;
            }
            if k == 1 {
                x.lock_pw = Some("x".into());
            }
            if k == 3 {
                app.date_bufs.insert(m, "2026".into());
            }
            a.check(&format!("note settings {k}"), small.is_some(), small, |c| app.settings_windows(c));
        }
        for tab in [ManageTab::Projects, ManageTab::Map, ManageTab::Timeline, ManageTab::Groups, ManageTab::Trash, ManageTab::Settings] {
            let name = match tab {
                ManageTab::Projects => "boards",
                ManageTab::Map => "map",
                ManageTab::Timeline => "timeline",
                ManageTab::Groups => "groups",
                ManageTab::Trash => "trash",
                ManageTab::Settings => "settings",
            };
            for small in [None, Some(Vec2::splat(10.0))] {
                let (mut app, p, m) = app(&ctx);
                app.manage_tab = tab;
                app.manage_project = Some(p);
                app.tl_unit = TlUnit::Custom;
                if tab == ManageTab::Trash {
                    app.db.memo_mut(m).unwrap().trashed = Some(Local::now());
                }
                app.status = tr("트레이 아이콘을 만들지 못했습니다. 종료는 스티커 창 우클릭 메뉴의 ‘종료’로 하세요.").into();
                let mut acts = vec![];
                a.check(&format!("manager › {name}"), true, small, |c| app.manage_window(c, &mut acts));
            }
        }
        for k in 0..4 {
            let (mut app, p, m) = app(&ctx);
            if k == 3 {
                app.db.memo_mut(m).unwrap().capture_box = true;
            }
            let kind = [MenuKind::Project(p), MenuKind::Memo(m), MenuKind::Editor(m), MenuKind::Memo(m)][k];
            app.db.project_mut(p).unwrap().always_top = true;
            app.menu = Some(PopMenu { kind, pos: egui::pos2(100.0, 100.0), seq: 1, seen_focus: false, height: 300.0, width: 240.0, frames: 0, area: None });
            let mut acts = vec![];
            let z = a.check(&format!("context menu {k}"), true, None, |c| app.menu_window(c, &mut acts));
            println!("menu {k} {lang}: {z:?}");
        }
        for small in [None, Some(Vec2::splat(10.0))] {
            let mut help = crate::help::Help::default();
            help.show_open();
            let mut sizes = Default::default();
            a.check("help", true, small, |c| {
                help.window(c, "C:\\Users\\someone\\AppData\\Roaming\\matdol-memo\\data.json", |_| {}, &mut sizes);
            });
            let (mut app, _, m) = app(&ctx);
            app.editors = vec![m];
            a.check("big editor", true, small, |c| app.editors(c));
        }
    }
    a.bad
}
