//! User interface
use crate::imelang;
use crate::listedit::{self, ListKey};
use crate::richtext::{self, St};
use crate::model::*;
use crate::tray::{Tray, TrayCmd};
use crate::capbox;
use crate::i18n::{tr, trf};
use chrono::{Datelike, Local, NaiveDate};
use eframe::egui::{self, text::LayoutJob, Color32, FontId, Id, RichText, Sense, Stroke, TextFormat, UiBuilder, Vec2};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

#[cfg(test)]
#[path = "cut_tests.rs"]
mod cut_tests;

#[derive(PartialEq, Clone, Copy)]
enum ManageTab {
    Projects,
    Settings,
    Trash,
    Map,
    Timeline,
    Groups,
}

#[derive(PartialEq, Clone, Copy)]
enum TlUnit {
    Day,
    Week,
    Month,
    Custom,
}

struct ClipHelper {
    /// Text in note format, without the images
    text: String,
    images: Vec<(String, String)>,
    done: Vec<usize>,
    at: Instant,
    pos: egui::Pos2,
    seq: u64,
}

/// Where a captured image goes
#[derive(Clone, Copy, Debug, PartialEq)]
enum CapTarget {
    /// The note being edited (at the cursor)
    Memo(u64),
    /// A new note in this board
    NewIn(u64),
}

/// A capture that is waiting to happen
struct CaptureJob {
    target: CapTarget,
    region: bool,
    /// Pick a window (captures the clicked window)
    window: bool,
    /// For "repeat last capture": the rectangle used that time
    repeat: Option<[i32; 4]>,
    due: Instant,
    delay: u32,
    /// Region selection for a GIF recording
    gif: bool,
}

/// GIF recording in progress
struct GifRec {
    target: CapTarget,
    /// Recorded region (screen coordinates, physical pixels). None = whole screen
    rect: Option<[i32; 4]>,
    fps: u32,
    end: Instant,
    start: Instant,
    next: Instant,
    frames: u32,
    /// true = MP4, false = GIF
    mp4: bool,
    /// (frame, seconds since recording started)
    tx: Option<std::sync::mpsc::Sender<(image::RgbaImage, f32)>>,
    worker: Option<std::thread::JoinHandle<Result<std::path::PathBuf, String>>>,
}

/// Move or copy to another board
struct TransferDlg {
    memo: u64,
    target: Option<u64>,
    with_children: bool,
}

/// Rectangle selection in progress
struct CaptureSel {
    target: CapTarget,
    shot: crate::capture::Shot,
    tex: egui::TextureHandle,
    start: Option<egui::Pos2>,
    cur: Option<egui::Pos2>,
    delay: u32,
    frames: u32,
    gif: bool,
    /// Window picking: the windows that were visible (front to back, screen coordinates)
    wins: Option<Vec<[i32; 4]>>,
}

enum EditOp {
    Cut,
    Copy,
    Paste(String),
    SelectAll,
}

enum Confirm {
    PurgeMemo(u64),
    PurgeProject(u64),
    EmptyTrash,
    RemoveAtt(u64, usize),
    /// Delete everything in the capture collection
    ClearCaptures(u64),
}

enum Action {
    Help,
    Select(u64),
    /// Go to a note: expand its folded board and parents, select it and scroll it into view
    Reveal(u64),
    Edit(u64),
    AddRoot(u64),
    AddChild(u64),
    AddSibling(u64),
    SetMode(u64, ViewMode),
    SetVisible(u64, bool),
    SetGroup(u64, Option<u64>),
    Trash(u64),
    AskPurge(u64),
    /// Delete all files of the capture collection (confirmation dialog)
    AskClearCaptures(u64),
    MoveUp(u64),
    MoveDown(u64),
    Indent(u64),
    Outdent(u64),
    /// Note background color (children too): preset color index
    MemoBg(u64, usize),
    /// Note background color (children too): custom color
    MemoBgCustom(u64, [u8; 3]),
    /// (dragged note, reference note, true = before the reference)
    MoveTo(u64, u64, bool),
    ToggleCollapse(u64),
    Unlock(u64),
    Lock(u64),
    PinHeight(u64, f32),
    Open(String),
    /// Show the containing folder in the file manager (bring an already open window to the front)
    ShowFolder(String),
    // Boards
    ProjRename(u64),
    ProjUp(u64),
    ProjDown(u64),
    ProjTrash(u64),
    ProjToggleCollapse(u64),
    /// Temporarily expand a folded board
    ProjPeek(u64),
    ProjToggleHidden(u64),
    ProjToggleTop(u64),
    ProjToggleTitle(u64),
    MemoToggleTitle(u64),
    /// Fold into a bottom tag / put back
    MemoDock(u64, bool),
    /// Reorder the bottom tags like this
    DockOrder(Vec<u64>),
    /// Note font (None = default font)
    MemoFont(u64, Option<u8>),
    MemoMarkdown(u64),
    ProjDockHidden(u64, bool),
    /// Anchor character for viewing (does not change the modified time)
    SetAnchor(u64, usize),
    /// Screen capture: (destination, whether it is a rectangle)
    /// 0 = whole screen, 1 = rectangle, 2 = window
    Capture(CapTarget, u8),
    /// Open the GIF recording settings window
    GifSetup(CapTarget),
    CaptureRepeat(CapTarget),
    CaptureDelay(u32),
    ProjManage(u64, ManageTab),
    ProjColor(u64, usize),
    ProjCustomColor(u64, [u8; 3]),
    ProjHide(u64),
    ProjPurge(u64),
    NewProject,
    ExportMd(u64),
    Quit,
    // The ☰ menu of the editor
    EditWindow(u64),
    /// Open the "move or copy to another board" window
    Transfer(u64),
    /// Lower a pinned board behind other windows for a moment
    ProjLower(u64),
    CopySel(u64),
    CopyAll(u64),
    ToggleTodo(u64, usize),
    EditPop(u64),
    EditorDone(u64),
    MemoSettings(u64),
    AttachPick(u64),
    AttInsert(u64, usize),
    AttCopy(u64, usize),
    AttRemove(u64, usize),
}

struct PwPrompt {
    memo: u64,
    buf: String,
    err: bool,
    then_edit: bool,
    seq: u64,
    frames: u32,
}

/// Text color of dangerous actions such as delete: dark red instead of bright red
const DARK_RED: Color32 = Color32::from_rgb(150, 60, 60);
const HEADER_H: f32 = 34.0;

#[derive(Clone, Copy)]
enum MenuKind {
    Project(u64),
    Memo(u64),
    Editor(u64),
}

#[derive(Default)]
struct EditOut {
    done: bool,
    menu: bool,
    /// Ctrl+Shift+Enter: finish editing and fold the board too
    fold: bool,
}

/// Context menu: shown as a separate borderless window so it can extend outside a small note window
struct PopMenu {
    kind: MenuKind,
    pos: egui::Pos2,
    seq: u64,
    seen_focus: bool,
    height: f32,
    width: f32,
    frames: u32,
    /// Screen area the menu may occupy (the monitor it was opened on)
    area: Option<egui::Rect>,
}

struct Row {
    id: u64,
    depth: usize,
    has_children: bool,
}

/// A folded board that is temporarily expanded: folds again when the mouse leaves, stays expanded if its content is clicked
struct Peek {
    since: Instant,
    /// Content was pressed: switch to expanded when the button is released
    keep: bool,
}

/// How long a temporarily lowered board waits, after the mouse leaves, before it is raised again
const LOWER_LINGER: std::time::Duration = std::time::Duration::from_secs(2);

/// State of a pinned board that is temporarily lowered
struct Lowered {
    since: Instant,
    /// Whether the mouse has entered the window area since it was lowered
    entered: bool,
    /// When the mouse left the window area
    left: Option<Instant>,
    /// Windows window handle (used to set the z-order directly)
    hwnd: Option<isize>,
}

pub struct MemoApp {
    help: crate::help::Help,
    /// The note being reordered by dragging its title bar
    drag_memo: Option<u64>,
    cap_job: Option<CaptureJob>,
    cap_sel: Option<CaptureSel>,
    /// GIF recording settings window (destination)
    gif_setup: Option<CapTarget>,
    /// "Move or copy to another board" window
    transfer: Option<TransferDlg>,
    /// Pinned boards that are temporarily lowered (topmost again once the mouse leaves their area)
    lowered: HashMap<u64, Lowered>,
    /// Folded boards being peeked at (the saved state stays folded)
    peek: HashMap<u64, Peek>,
    /// Boards raised again after being lowered: verify until this time that they really are on top
    relift: HashMap<u64, (Option<isize>, Instant)>,
    /// GIF recording waiting to start (destination, start time, region)
    gif_wait: Option<(CapTarget, Instant, Option<[i32; 4]>)>,
    gif_rec: Option<GifRec>,
    native_ppp: f32,
    /// Outer rectangles of board windows (for magnetic snapping)
    win_rects: HashMap<u64, egui::Rect>,
    /// Tracks board window movement: (last position, when it started moving)
    snap_watch: HashMap<u64, (egui::Rect, Option<Instant>)>,
    /// The board whose hidden title bar is currently peeking
    hdr_peek: HashSet<u64>,
    memo_peek: HashSet<u64>,
    /// Note rows drawn this frame (id, rect, depth) / those of the previous frame (per board)
    row_rects: Vec<(u64, egui::Rect, usize)>,
    row_prev: HashMap<u64, Vec<(u64, egui::Rect, usize)>>,
    db: Db,
    dirty: bool,
    save_failed: bool,
    /// last_change at the time glyphs missing from the fonts were looked up (looked up again when it changes)
    glyphs_checked: Option<Instant>,
    last_change: Instant,
    tray: Tray,
    notes_hidden: bool,
    win_init: HashMap<u64, ([f32; 2], [f32; 2])>,
    /// Initial size of each open window (by window name). Set only once on opening, so resizing does not jitter
    open_sizes: HashMap<String, [f32; 2]>,
    /// Whether to delete attachment files on permanent delete (choice in the dialog, default yes)
    purge_files: bool,
    /// Whether a capture was in progress last frame (hide/show commands are sent only on change)
    was_capturing: bool,
    /// Whether start at login is on (read once at startup)
    autostart_on: bool,
    /// Boards already checked for being off-screen at first show
    onscreen_checked: HashSet<u64>,
    /// Number of boards moved because they were off-screen (to cascade them)
    gathered: usize,
    /// Hide/show command to send to board and editor windows this frame
    vis_cmd: Option<bool>,
    pending_size: Vec<(u64, [f32; 2])>,
    focus_manage: bool,
    menu: Option<PopMenu>,
    menu_seq: u64,
    last_sel: HashMap<u64, (usize, usize)>,
    menu_sel: HashMap<u64, (usize, usize)>,
    pending_style: HashMap<u64, (St, usize)>,
    memo_settings: HashSet<u64>,
    trash_request: HashSet<u64>,
    pw_prompt: Option<PwPrompt>,
    pw_bufs: HashMap<u64, String>,
    master_bufs: [String; 3],
    master_msg: String,
    group_date_bufs: HashMap<u64, (String, String)>,
    editor_pos: HashMap<u64, [f32; 2]>,
    rename_focus: bool,
    inline_edit: Option<u64>,
    inline_rect: Option<egui::Rect>,
    inline_seen_focus: bool,
    copy_sel: Option<u64>,
    /// The last finished text selection (filled by the SelWatch plugin)
    sel_last: std::sync::Arc<std::sync::Mutex<SelShared>>,
    sel_hooked: bool,
    /// Captured selection text (used by "copy selection" in the menu)
    sel_text: Option<String>,
    /// Helper for copying text and images separately (for input boxes such as Claude's that drop text when there is an image)
    clip_helper: Option<ClipHelper>,
    /// Last known mouse position (screen coordinates)
    last_ptr: Option<egui::Pos2>,
    /// Range to select when editing starts from a double click in the body (start, end)
    edit_sel: HashMap<u64, (usize, usize)>,
    copy_out: Option<String>,
    /// Incremented each time editing starts, so the edit box is sized from the note's current height
    edit_epoch: HashMap<u64, u32>,
    /// The note just jumped to: scroll there and flash its border briefly
    reveal_at: Option<(u64, Instant)>,
    caps: bool,
    /// Last cursor while editing (becomes the note's view anchor when editing ends)
    last_cursor: HashMap<u64, usize>,
    /// Notes not yet scrolled to their view anchor
    anchor_pending: HashSet<u64>,
    /// Height of the anchor character inside the body, last seen scroll position
    anchor_y: HashMap<u64, f32>,
    anchor_off: HashMap<u64, f32>,
    anchor_settle: HashMap<u64, u8>,
    pinned_top: bool,
    inject: Vec<(u64, egui::Event)>,
    /// Current input language symbol ("A" = English)
    ime_sym: &'static str,
    /// When the input language changed and the new symbol (for the small bubble below the cursor)
    ime_flash: Option<(Instant, &'static str)>,
    raised_at: Option<Instant>,
    raised: bool,
    raise_seen: bool,
    raise_lost: Option<Instant>,
    raise_focus: HashSet<u64>,
    frame_focus: bool,
    inline_scroll: u8,
    edit_focus: HashSet<u64>,
    focus_project: Option<u64>,
    hover_row: Option<u64>,
    selected: Option<u64>,
    editors: Vec<u64>,
    date_bufs: HashMap<u64, String>,
    path_bufs: HashMap<u64, String>,
    unlocked: HashSet<u64>,
    show_hidden: HashSet<u64>,
    show_manage: bool,
    manage_tab: ManageTab,
    manage_project: Option<u64>,
    map_horizontal: bool,
    tl_unit: TlUnit,
    new_section: (String, String),
    new_group: String,
    confirm: Option<Confirm>,
    renaming: Option<(u64, String)>,
    status: String,
}

fn c(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

impl MemoApp {
    pub fn new(db: Db, tray: Tray, ctx: &egui::Context) -> Self {
        let pending_anchor: HashSet<u64> = db.memos.iter().filter(|m| m.anchor.is_some()).map(|m| m.id).collect();
        ctx.set_zoom_factor(db.settings.zoom);
        let first = db.projects.iter().find(|p| p.trashed.is_none()).map(|p| p.id);
        let status = if tray.ok { String::new() } else { tr("트레이 아이콘을 만들지 못했습니다. 종료는 스티커 창 우클릭 메뉴의 ‘종료’로 하세요.").into() };
        MemoApp {
            db,
            dirty: false,
            save_failed: false,
            glyphs_checked: None,
            last_change: Instant::now(),
            tray,
            notes_hidden: false,
            win_init: HashMap::new(),
            open_sizes: HashMap::new(),
            purge_files: true,
            was_capturing: false,
            autostart_on: crate::autostart::is_enabled(),
            onscreen_checked: HashSet::new(),
            gathered: 0,
            vis_cmd: None,
            pending_size: vec![],
            focus_manage: false,
            menu: None,
            menu_seq: 0,
            last_sel: HashMap::new(),
            menu_sel: HashMap::new(),
            pending_style: HashMap::new(),
            memo_settings: HashSet::new(),
            trash_request: HashSet::new(),
            pw_prompt: None,
            pw_bufs: HashMap::new(),
            master_bufs: Default::default(),
            master_msg: String::new(),
            group_date_bufs: HashMap::new(),
            editor_pos: HashMap::new(),
            rename_focus: false,
            drag_memo: None,
            cap_job: None,
            cap_sel: None,
            gif_setup: None,
            transfer: None,
            lowered: HashMap::new(),
            peek: HashMap::new(),
            relift: HashMap::new(),
            gif_wait: None,
            gif_rec: None,
            native_ppp: 1.0,
            win_rects: HashMap::new(),
            snap_watch: HashMap::new(),
            hdr_peek: HashSet::new(),
            memo_peek: HashSet::new(),
            help: Default::default(),
            row_rects: vec![],
            row_prev: HashMap::new(),
            inline_edit: None,
            inline_rect: None,
            inline_seen_focus: false,
            copy_sel: None,
            sel_last: Default::default(),
            sel_hooked: false,
            sel_text: None,
            clip_helper: None,
            last_ptr: None,
            edit_sel: HashMap::new(),
            copy_out: None,
            edit_epoch: HashMap::new(),
            reveal_at: None,
            caps: false,
            last_cursor: HashMap::new(),
            anchor_pending: pending_anchor,
            anchor_y: HashMap::new(),
            anchor_off: HashMap::new(),
            anchor_settle: HashMap::new(),
            pinned_top: false,
            inject: vec![],
            ime_sym: "A",
            ime_flash: None,
            raised_at: None,
            raised: false,
            raise_seen: false,
            raise_lost: None,
            raise_focus: HashSet::new(),
            frame_focus: false,
            inline_scroll: 0,
            edit_focus: HashSet::new(),
            focus_project: None,
            hover_row: None,
            selected: None,
            editors: vec![],
            date_bufs: HashMap::new(),
            path_bufs: HashMap::new(),
            unlocked: HashSet::new(),
            show_hidden: HashSet::new(),
            show_manage: false,
            manage_tab: ManageTab::Projects,
            manage_project: first,
            map_horizontal: true,
            tl_unit: TlUnit::Day,
            new_section: (Local::now().date_naive().to_string(), String::new()),
            new_group: String::new(),
            confirm: None,
            renaming: None,
            status,
        }
    }

    fn needs_pw(&self, id: u64) -> bool {
        let s = &self.db.settings;
        self.db.memo(id).map(|m| m.lock_pw.is_some()).unwrap_or(false) || (s.lock_all_with_master && s.master_pw.is_some())
    }

    fn ask_pw(&mut self, id: u64, then_edit: bool) {
        self.menu_seq += 1;
        self.pw_prompt = Some(PwPrompt { memo: id, buf: String::new(), err: false, then_edit, seq: self.menu_seq, frames: 0 });
    }

    fn check_pw(&self, id: u64, input: &str) -> bool {
        let h = pw_hash(input);
        let memo_ok = self.db.memo(id).and_then(|m| m.lock_pw.clone()) == Some(h.clone());
        memo_ok || self.db.settings.master_pw.as_deref() == Some(h.as_str())
    }

    /// Lock password window
    fn pw_window(&mut self, ctx: &egui::Context) {
        let Some(pp) = &self.pw_prompt else { return };
        let (memo, seq) = (pp.memo, pp.seq);
        let Some(m) = self.db.memo(memo).cloned() else {
            self.pw_prompt = None;
            return;
        };
        const W: f32 = 320.0;
        let size = self.fitted("pw", [W, 120.0]);
        let mut want = size;
        let first: String = Db::short_title(&m).chars().next().map(|c| c.to_string()).unwrap_or_default();
        let builder = egui::ViewportBuilder::default()
            .with_title(tr("자물쇠 풀기"))
            .with_inner_size(size)
            .with_resizable(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_icon(crate::tray::app_icon_data());
        let mut result: Option<bool> = None;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of(("pw", seq)), builder, |ui, _class| {
            let vctx = ui.ctx().clone();
            let pp = self.pw_prompt.as_mut().unwrap();
            pp.frames += 1;
            if pp.frames == 2 {
                vctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            if vctx.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)) {
                result = Some(false);
            }
            egui::CentralPanel::default().show(ui, |ui| {
                want = crate::chrome::fit_body(ui, W, 0.0, |ui| {
                ui.label(trf("🔒 ‘{}…’ 메모의 비밀번호", &[&first]));
                let r = ui.add(egui::TextEdit::singleline(&mut pp.buf).password(true).desired_width(f32::INFINITY));
                if pp.frames <= 3 {
                    r.request_focus();
                }
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if pp.err {
                    ui.label(RichText::new(tr("비밀번호가 틀렸습니다")).color(DARK_RED).small());
                }
                ui.horizontal(|ui| {
                    if ui.button(tr("풀기")).clicked() || enter {
                        result = Some(true);
                    }
                    if ui.button(tr("취소")).clicked() {
                        result = Some(false);
                    }
                });
                });
            });
        });
        self.fit_to(ctx, "pw", want);
        match result {
            Some(true) => {
                let pp = self.pw_prompt.as_ref().unwrap();
                if self.check_pw(memo, &pp.buf.clone()) {
                    let then_edit = pp.then_edit;
                    self.pw_prompt = None;
                    self.unlocked.insert(memo);
                    if then_edit {
                        self.open_editor(memo);
                    }
                } else {
                    let pp = self.pw_prompt.as_mut().unwrap();
                    pp.err = true;
                    pp.buf.clear();
                }
            }
            Some(false) => self.pw_prompt = None,
            None => {}
        }
    }

    /// Export a board to a single Markdown file
    fn export_md(&self, pid: u64, dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
        let p = self.db.project(pid).ok_or_else(|| std::io::Error::other(tr("메모판 없음")))?;
        let mut out = trf("# {}\n\n_내보낸 때: {}_\n\n", &[&p.name, &Local::now().format("%Y-%m-%d %H:%M")]);
        if !p.groups.is_empty() {
            out.push_str(tr("## 그룹\n\n"));
            for g in &p.groups {
                let range = match (g.start, g.end) {
                    (None, None) => String::new(),
                    (a, b) => format!(" ({} ~ {})", a.map(|d| d.to_string()).unwrap_or_default(), b.map(|d| d.to_string()).unwrap_or_default()),
                };
                out.push_str(&format!("- {}{}\n", g.name, range));
            }
            out.push_str(tr("\n## 메모\n\n"));
        }
        fn walk(app: &MemoApp, pid: u64, parent: Option<u64>, depth: usize, out: &mut String) {
            for id in app.db.children(pid, parent) {
                if app.db.hidden_box(id) {
                    continue;
                }
                let m = app.db.memo(id).unwrap();
                let pad = "  ".repeat(depth);
                let hidden = m.mode == ViewMode::Locked && app.needs_pw(id);
                let title = if hidden { tr("🔒 (잠긴 메모)").to_string() } else { Db::short_title(m) };
                let mut meta = vec![m.date.to_string()];
                if let Some(g) = app.group_name(m) {
                    meta.push(trf("그룹: {}", &[&g]));
                }
                out.push_str(&format!("{pad}- **{title}** _({})_\n", meta.join(" · ")));
                if !hidden {
                    for line in m.body.lines() {
                        let line = listedit::to_markdown_line(line);
                        out.push_str(&format!("{pad}  {line}\n"));
                    }
                    for a in &m.attachments {
                        let url = a.path.replace('\\', "/").replace('%', "%25").replace(' ', "%20").replace('#', "%23").replace('(', "%28").replace(')', "%29");
                        out.push_str(&trf("{}  - 첨부 [@{}](file:///{}) ({})\n", &[&pad, &a.label, &url.trim_start_matches('/'), &a.orig_name]));
                    }
                }
                walk(app, pid, Some(id), depth + 1, out);
            }
        }
        walk(self, pid, None, 0, &mut out);
        let safe: String = p.name.chars().map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c }).collect();
        let path = dir.join(format!("{safe}.md"));
        std::fs::write(&path, out)?;
        Ok(path)
    }

    fn touch(&mut self) {
        self.dirty = true;
        self.last_change = Instant::now();
    }

    fn sorted_projects(&self) -> Vec<u64> {
        let mut v: Vec<&Project> = self.db.projects.iter().filter(|p| p.trashed.is_none()).collect();
        v.sort_by_key(|p| p.order);
        v.into_iter().map(|p| p.id).collect()
    }

    /// Start editing: inside the board window if it is visible, otherwise in the editor window
    fn open_editor(&mut self, id: u64) {
        let Some(m) = self.db.memo(id).cloned() else { return };
        let proj_visible = self.db.project(m.project).map(|p| p.visible).unwrap_or(false);
        if self.notes_hidden || !proj_visible || self.editors.contains(&id) || (!m.visible && !self.show_hidden.contains(&m.project)) {
            self.open_editor_window(id);
            return;
        }
        // Expand folded parents and the board
        let mut cur = m.parent;
        while let Some(pid) = cur {
            let Some(pm) = self.db.memo_mut(pid) else { break };
            if pm.collapsed {
                pm.collapsed = false;
                self.touch();
            }
            cur = self.db.memo(pid).and_then(|x| x.parent);
        }
        if self.db.project(m.project).map(|p| p.collapsed).unwrap_or(false) {
            self.apply(vec![Action::ProjToggleCollapse(m.project)]);
        }
        self.inline_edit = Some(id);
        self.inline_rect = None;
        self.inline_seen_focus = false;
        self.inline_scroll = 4;
        self.edit_focus.insert(id);
        self.focus_project = Some(m.project);
        self.date_bufs.insert(id, m.date.to_string());
        self.selected = Some(id);
    }

    /// Go to a note (letter circles of a folded board, bottom tags, ...)
    fn reveal(&mut self, id: u64) {
        let Some(m) = self.db.memo(id).cloned() else { return };
        let mut cur = m.parent;
        while let Some(pid) = cur {
            if let Some(pm) = self.db.memo_mut(pid) {
                if pm.collapsed {
                    pm.collapsed = false;
                    self.touch();
                }
            }
            cur = self.db.memo(pid).and_then(|x| x.parent);
        }
        if self.db.project(m.project).map(|p| p.collapsed).unwrap_or(false) {
            self.apply(vec![Action::ProjToggleCollapse(m.project)]);
        }
        self.selected = Some(id);
        self.reveal_at = Some((id, Instant::now()));
        self.focus_project = Some(m.project);
    }

    fn open_editor_window(&mut self, id: u64) {
        if self.inline_edit == Some(id) {
            self.inline_edit = None;
        }
        if !self.editors.contains(&id) {
            self.editors.push(id);
        }
        if let Some(m) = self.db.memo(id) {
            self.date_bufs.insert(id, m.date.to_string());
        }
        self.edit_focus.insert(id);
        self.selected = Some(id);
    }

    fn close_editor(&mut self, id: u64) {
        if self.inline_edit == Some(id) {
            self.inline_edit = None;
        }
        self.editor_pos.remove(&id);
        self.inject.retain(|(x, _)| *x != id);
        if let Some(c) = self.last_cursor.remove(&id) {
            if let Some(m) = self.db.memo_mut(id) {
                m.anchor = Some(c as u32);
            }
            self.anchor_pending.insert(id);
            self.anchor_off.remove(&id);
            // Drop positions measured with the old text layout and measure again
            self.anchor_y.remove(&id);
            self.touch();
        }
        self.editors.retain(|e| *e != id);
        self.memo_settings.remove(&id);
        self.date_bufs.remove(&id);
        self.pending_style.remove(&id);
        self.edit_focus.remove(&id);
    }

    /// Editor background = note background color (or the group color, or the board paper color)
    fn paper_of(&self, m: &Memo) -> Color32 {
        let f = self.memo_fill(m);
        if f.a() == 255 {
            f
        } else {
            self.db.project(m.project).map(|p| lerp_col(project_fill(p), Color32::WHITE, 0.35)).unwrap_or(Color32::WHITE)
        }
    }

    fn memo_fill(&self, m: &Memo) -> Color32 {
        if m.capture_box {
            return capbox::solid(m.id);
        }
        if let Some(x) = m.bg_custom {
            return c(x);
        }
        if m.bg_color > 0 && m.bg_color < BG_COLORS.len() {
            return c(BG_COLORS[m.bg_color].1);
        }
        if let (Some(g), Some(p)) = (m.group, self.db.project(m.project)) {
            if let Some(gr) = p.groups.iter().find(|x| x.id == g) {
                return c(GROUP_COLORS[gr.color % GROUP_COLORS.len()].1);
            }
        }
        Color32::from_white_alpha(130)
    }

    fn group_name(&self, m: &Memo) -> Option<String> {
        let p = self.db.project(m.project)?;
        let g = m.group?;
        p.groups.iter().find(|x| x.id == g).map(|g| g.name.clone())
    }

    fn collect_rows(&self, project: u64, parent: Option<u64>, depth: usize, show_hidden: bool, out: &mut Vec<Row>) {
        for id in self.db.children(project, parent) {
            let m = self.db.memo(id).unwrap();
            if m.docked || (m.empty_capture_box() && self.db.children(project, Some(id)).is_empty()) {
                // Notes folded into bottom tags leave the list together with their children. An empty capture collection is not shown either
                continue;
            }
            let kids = !self.db.children(project, Some(id)).is_empty();
            if m.visible || show_hidden {
                out.push(Row { id, depth, has_children: kids });
                if !m.collapsed {
                    self.collect_rows(project, Some(id), depth + 1, show_hidden, out);
                }
            } else {
                // Children of a hidden note are shown one level up
                self.collect_rows(project, Some(id), depth, show_hidden, out);
            }
        }
    }

    // ------------------------------------------------------------------
    // Action handling
    // ------------------------------------------------------------------
    fn apply(&mut self, actions: Vec<Action>) {
        for a in actions {
            match a {
                Action::Help => self.help.show_open(),
                Action::Select(id) => {
                    if self.inline_edit.is_some() && self.inline_edit != Some(id) {
                        self.inline_edit = None;
                    }
                    self.selected = Some(id)
                }
                // The capture collection is not editable (choosing it with Enter, the map or the timeline just shows it)
                Action::Edit(id) | Action::EditWindow(id) | Action::EditPop(id) if self.db.memo(id).map(|m| m.capture_box).unwrap_or(false) => {
                    if let Some(m) = self.db.memo_mut(id).filter(|m| m.docked) {
                        m.docked = false;
                        m.dock_order = None;
                        self.touch();
                    }
                    self.reveal(id);
                }
                Action::EditWindow(id) => self.open_editor_window(id),
                Action::ProjLower(p) => {
                    self.relift.remove(&p);
                    self.lowered.insert(p, Lowered { since: Instant::now(), entered: false, left: None, hwnd: None });
                    self.menu = None;
                }
                Action::Transfer(id) => {
                    let cur = self.db.memo(id).map(|m| m.project);
                    let first = self.db.projects.iter().find(|p| Some(p.id) != cur && p.trashed.is_none()).map(|p| p.id);
                    self.transfer = Some(TransferDlg { memo: id, target: first, with_children: true });
                }
                Action::Reveal(id) => self.reveal(id),
                Action::CopySel(pid) => {
                    if let Some(t) = self.sel_text.take() {
                        self.put_clipboard(&t, None);
                        self.status = tr("선택한 부분을 복사했습니다.").into();
                    } else {
                        self.copy_sel = Some(pid);
                    }
                }
                Action::ToggleTodo(id, i) => {
                    if let Some(m) = self.db.memo_mut(id) {
                        if let Some(t) = listedit::toggle_todo_at(&m.body, i) {
                            m.body = t;
                            m.updated = Local::now();
                        }
                    }
                    self.touch();
                }
                Action::CopyAll(id) => {
                    if let Some(b) = self.db.memo(id).map(|m| m.body.clone()) {
                        self.put_clipboard(&b, Some(id));
                        self.status = tr("메모 내용을 복사했습니다.").into();
                    }
                }
                Action::EditPop(id) => {
                    let locked = self.db.memo(id).map(|m| m.mode == ViewMode::Locked).unwrap_or(false) && !self.unlocked.contains(&id);
                    if locked && self.needs_pw(id) {
                        self.ask_pw(id, true);
                    } else {
                        if locked {
                            self.unlocked.insert(id);
                        }
                        self.open_editor_window(id);
                    }
                }
                Action::EditorDone(id) => self.close_editor(id),
                Action::MemoSettings(id) => {
                    self.memo_settings.insert(id);
                }
                Action::AttachPick(id) => {
                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                        if let Some(m) = self.db.memo_mut(id) {
                            match attach_file(m, &path) {
                                Ok(label) => self.status = trf("@{} 첨부됨", &[&label]),
                                Err(e) => self.status = trf("첨부 실패: {}", &[&e]),
                            }
                        }
                        self.touch();
                    }
                }
                Action::AttCopy(id, i) => {
                    if let Some(a) = self.db.memo(id).and_then(|m| m.attachments.get(i)).cloned() {
                        self.status = if clip_copy_attachment(&a.path) {
                            if is_image_path(&a.path) { tr("그림을 복사했습니다.").into() } else { tr("파일을 복사했습니다.").into() }
                        } else {
                            tr("복사하지 못했습니다.").into()
                        };
                    }
                }
                Action::AttInsert(id, i) => {
                    if let Some(m) = self.db.memo_mut(id) {
                        if let Some(a) = m.attachments.get(i) {
                            let t = format!(" @{}", a.label);
                            m.body.push_str(&t);
                        }
                    }
                    self.touch();
                }
                Action::AttRemove(id, i) => self.confirm = Some(Confirm::RemoveAtt(id, i)),
                Action::Edit(id) => {
                    let locked = self.db.memo(id).map(|m| m.mode == ViewMode::Locked).unwrap_or(false) && !self.unlocked.contains(&id);
                    if locked && self.needs_pw(id) {
                        self.ask_pw(id, true);
                    } else {
                        if locked {
                            self.unlocked.insert(id);
                        }
                        self.open_editor(id);
                    }
                }
                Action::AddRoot(p) => {
                    let id = self.db.add_memo(p, None);
                    self.open_editor(id);
                    self.touch();
                }
                Action::AddChild(pid) => {
                    if let Some(proj) = self.db.memo(pid).map(|m| m.project) {
                        let id = self.db.add_memo(proj, Some(pid));
                        if let Some(m) = self.db.memo_mut(pid) {
                            m.collapsed = false;
                        }
                        self.open_editor(id);
                        self.touch();
                    }
                }
                Action::AddSibling(sid) => {
                    if let Some((proj, parent, group)) = self.db.memo(sid).map(|m| (m.project, m.parent, m.group)) {
                        let id = self.db.add_memo(proj, parent);
                        if let Some(m) = self.db.memo_mut(id) {
                            m.group = group;
                        }
                        self.open_editor(id);
                        self.touch();
                    }
                }
                Action::SetMode(id, mode) => {
                    if let Some(m) = self.db.memo_mut(id) {
                        m.mode = mode;
                    }
                    self.unlocked.remove(&id);
                    self.touch();
                }
                Action::SetVisible(id, v) => {
                    if let Some(m) = self.db.memo_mut(id) {
                        m.visible = v;
                    }
                    self.touch();
                }
                Action::SetGroup(id, g) => {
                    if let Some(m) = self.db.memo_mut(id) {
                        m.group = g;
                    }
                    self.touch();
                }
                Action::Trash(id) if self.db.memo(id).map(|m| m.capture_box).unwrap_or(false) => {}
                Action::Trash(id) => {
                    self.db.trash_memo(id);
                    self.close_editor(id);
                    self.status = tr("휴지통으로 옮겼습니다. 관리 창의 휴지통에서 되살릴 수 있습니다.").into();
                    self.touch();
                }
                Action::AskPurge(id) if self.db.memo(id).map(|m| m.capture_box).unwrap_or(false) => {}
                Action::AskPurge(id) => {
                    self.purge_files = true;
                    self.confirm = Some(Confirm::PurgeMemo(id));
                }
                Action::ShowFolder(p) => {
                    if !crate::explorer::show(&p) {
                        self.status = tr("폴더를 찾을 수 없습니다.").into();
                    }
                }
                Action::AskClearCaptures(id) => self.confirm = Some(Confirm::ClearCaptures(id)),
                Action::MoveUp(id) | Action::MoveDown(id) => {
                    let up = matches!(a, Action::MoveUp(_));
                    if let Some((proj, parent)) = self.db.memo(id).map(|m| (m.project, m.parent)) {
                        let sibs = self.db.children(proj, parent);
                        if let Some(i) = sibs.iter().position(|x| *x == id) {
                            let j = if up { i.checked_sub(1) } else { (i + 1 < sibs.len()).then_some(i + 1) };
                            if let Some(j) = j {
                                let (oi, oj) = (self.db.memo(sibs[i]).unwrap().order, self.db.memo(sibs[j]).unwrap().order);
                                self.db.memo_mut(sibs[i]).unwrap().order = oj;
                                self.db.memo_mut(sibs[j]).unwrap().order = oi;
                                self.touch();
                            }
                        }
                    }
                }
                Action::MemoBg(id, i) => {
                    for sid in self.db.subtree(id) {
                        if let Some(m) = self.db.memo_mut(sid) {
                            m.bg_color = i;
                            m.bg_custom = None;
                        }
                    }
                    self.touch();
                }
                Action::MemoBgCustom(id, rgb) => {
                    for sid in self.db.subtree(id) {
                        if let Some(m) = self.db.memo_mut(sid) {
                            m.bg_custom = Some(rgb);
                        }
                    }
                    self.touch();
                }
                Action::MoveTo(id, target, before) => {
                    if id != target && !self.db.subtree(id).contains(&target) {
                        if let Some((proj, parent)) = self.db.memo(target).map(|t| (t.project, t.parent)) {
                            let mut sibs: Vec<u64> = self.db.children(proj, parent).into_iter().filter(|x| *x != id).collect();
                            let i = sibs.iter().position(|x| *x == target).unwrap_or(sibs.len());
                            sibs.insert(if before { i } else { i + 1 }, id);
                            for (k, sid) in sibs.iter().enumerate() {
                                self.db.memo_mut(*sid).unwrap().order = k as i64 + 1;
                            }
                            let m = self.db.memo_mut(id).unwrap();
                            m.parent = parent;
                            m.project = proj;
                            self.selected = Some(id);
                            self.touch();
                        }
                    }
                }
                Action::Indent(id) => {
                    // Become a child of the sibling right above
                    if let Some((proj, parent)) = self.db.memo(id).map(|m| (m.project, m.parent)) {
                        let sibs = self.db.children(proj, parent);
                        if let Some(i) = sibs.iter().position(|x| *x == id) {
                            if i > 0 {
                                let newp = sibs[i - 1];
                                let order = self.db.next_order(proj, Some(newp));
                                let m = self.db.memo_mut(id).unwrap();
                                m.parent = Some(newp);
                                m.order = order;
                                self.db.memo_mut(newp).unwrap().collapsed = false;
                                self.touch();
                            }
                        }
                    }
                }
                Action::Outdent(id) => {
                    if let Some(pid) = self.db.memo(id).and_then(|m| m.parent) {
                        let (gp, porder) = self.db.memo(pid).map(|p| (p.parent, p.order)).unwrap();
                        let proj = self.db.memo(id).unwrap().project;
                        // Shift later siblings so it comes right after its parent
                        for s in self.db.children(proj, gp) {
                            let m = self.db.memo_mut(s).unwrap();
                            if m.order > porder {
                                m.order += 1;
                            }
                        }
                        let m = self.db.memo_mut(id).unwrap();
                        m.parent = gp;
                        m.order = porder + 1;
                        self.touch();
                    }
                }
                Action::ToggleCollapse(id) => {
                    if let Some(m) = self.db.memo_mut(id) {
                        m.collapsed = !m.collapsed;
                    }
                    self.touch();
                }
                Action::Unlock(id) => {
                    if self.needs_pw(id) {
                        self.ask_pw(id, false);
                    } else {
                        self.unlocked.insert(id);
                    }
                }
                Action::Lock(id) => {
                    self.unlocked.remove(&id);
                }
                Action::PinHeight(id, h) => {
                    if let Some(m) = self.db.memo_mut(id) {
                        if (m.pin_height - h).abs() > 0.5 {
                            m.pin_height = h;
                            self.touch();
                        }
                    }
                }
                Action::Open(path) => open_path(&path),
                Action::ProjRename(p) => {
                    let name = self.db.project(p).map(|p| p.name.clone()).unwrap_or_default();
                    self.renaming = Some((p, name));
                    self.rename_focus = true;
                }
                Action::ProjUp(p) | Action::ProjDown(p) => {
                    let up = matches!(a, Action::ProjUp(_));
                    let list = self.sorted_projects();
                    if let Some(i) = list.iter().position(|x| *x == p) {
                        let j = if up { i.checked_sub(1) } else { (i + 1 < list.len()).then_some(i + 1) };
                        if let Some(j) = j {
                            let (oi, oj) = (self.db.project(list[i]).unwrap().order, self.db.project(list[j]).unwrap().order);
                            self.db.project_mut(list[i]).unwrap().order = oj;
                            self.db.project_mut(list[j]).unwrap().order = oi;
                            self.touch();
                        }
                    }
                }
                Action::ProjTrash(p) => {
                    if let Some(pr) = self.db.project_mut(p) {
                        pr.trashed = Some(Local::now());
                    }
                    self.status = tr("메모판을 휴지통으로 옮겼습니다.").into();
                    self.touch();
                }
                Action::ProjPeek(p) => {
                    if let Some(pr) = self.db.project(p).filter(|pr| pr.collapsed) {
                        let size = pr.size.unwrap_or([300.0, 380.0]);
                        self.pending_size.push((p, size));
                        self.peek.insert(p, Peek { since: Instant::now(), keep: false });
                        self.menu = None;
                    }
                }
                Action::ProjToggleCollapse(p) => {
                    if let Some(pr) = self.db.project_mut(p) {
                        pr.collapsed = !pr.collapsed;
                        let size = pr.size.unwrap_or([300.0, 380.0]);
                        let target = if pr.collapsed { [size[0], HEADER_H] } else { size };
                        self.pending_size.push((p, target));
                    }
                    self.touch();
                }
                Action::Capture(target, mode) => {
                    let delay = self.db.settings.capture_delay;
                    self.cap_job = Some(CaptureJob { target, region: mode == 1, window: mode == 2, repeat: None, due: Instant::now() + std::time::Duration::from_millis(400 + delay as u64 * 1000), delay, gif: false });
                }
                Action::GifSetup(target) => {
                    if self.gif_rec.is_none() {
                        self.gif_setup = Some(target);
                    }
                }
                Action::CaptureRepeat(target) => {
                    if let Some(spec) = self.db.settings.last_capture {
                        self.cap_job = Some(CaptureJob { target, region: spec.region, window: false, repeat: spec.region.then_some(spec.rect), due: Instant::now() + std::time::Duration::from_millis(400 + spec.delay as u64 * 1000), delay: spec.delay, gif: false });
                    }
                }
                Action::DockOrder(ids) => {
                    // Collect the places (parent, order) the tags occupied in the board, top to bottom,
                    // and seat them again in the new tag order = they trade places in the board's overall order
                    if let Some(proj) = ids.first().and_then(|i| self.db.memo(*i)).map(|m| m.project) {
                        let order = self.db.display_order(proj);
                        let mut cur: Vec<u64> = ids.clone();
                        cur.sort_by_key(|i| order.iter().position(|x| x == i).unwrap_or(usize::MAX));
                        let slots: Vec<(Option<u64>, i64)> = cur.iter().filter_map(|i| self.db.memo(*i)).map(|m| (m.parent, m.order)).collect();
                        // A note cannot go under its own child (then only the tag order changes)
                        let ok = slots.len() == ids.len() && ids.iter().zip(slots.iter()).all(|(id, (par, _))| par.map(|p| !self.db.subtree(*id).contains(&p)).unwrap_or(true));
                        if ok {
                            for (id, (par, ord)) in ids.iter().zip(slots.iter()) {
                                if let Some(m) = self.db.memo_mut(*id) {
                                    m.parent = *par;
                                    m.order = *ord;
                                }
                            }
                        } else {
                            self.status = tr("메모를 자기 하위 메모 자리로는 옮길 수 없어 순서를 바꾸지 않았습니다.").into();
                        }
                        for (k, id) in ids.iter().enumerate() {
                            if let Some(m) = self.db.memo_mut(*id) {
                                m.dock_order = Some(k as i64);
                            }
                        }
                    }
                    self.touch();
                }
                Action::CaptureDelay(d) => {
                    self.db.settings.capture_delay = d;
                    self.touch();
                }
                Action::MemoDock(id, on) => {
                    if self.inline_edit == Some(id) {
                        self.inline_edit = None;
                    }
                    let next = self.db.memos.iter().filter(|m| m.docked).filter_map(|m| m.dock_order).max().map(|x| x + 1).unwrap_or(1_000_000);
                    if let Some(m) = self.db.memo_mut(id) {
                        m.docked = on;
                        // Newly folded ones go to the end
                        m.dock_order = if on { Some(next) } else { None };
                    }
                    if !on {
                        self.reveal(id);
                    }
                    self.touch();
                }
                Action::MemoFont(id, f) => {
                    if let Some(m) = self.db.memo_mut(id) {
                        m.font = f;
                    }
                    self.touch();
                }
                Action::SetAnchor(id, a) => {
                    if let Some(m) = self.db.memo_mut(id) {
                        if m.anchor != Some(a as u32) {
                            m.anchor = Some(a as u32);
                            self.touch();
                        }
                    }
                }
                Action::ProjDockHidden(pid, h) => {
                    if let Some(pr) = self.db.project_mut(pid) {
                        pr.dock_hidden = h;
                    }
                    self.touch();
                }
                Action::MemoMarkdown(id) => {
                    if let Some(m) = self.db.memo_mut(id) {
                        m.markdown = !m.markdown;
                    }
                    self.touch();
                }
                Action::MemoToggleTitle(id) => {
                    if let Some(m) = self.db.memo_mut(id) {
                        m.hide_title = !m.hide_title;
                    }
                    self.memo_peek.remove(&id);
                    self.touch();
                }
                Action::ProjToggleTitle(p) => {
                    if let Some(pr) = self.db.project_mut(p) {
                        pr.hide_title = !pr.hide_title;
                    }
                    self.hdr_peek.remove(&p);
                    self.touch();
                }
                Action::ProjToggleTop(p) => {
                    if let Some(pr) = self.db.project_mut(p) {
                        pr.always_top = !pr.always_top;
                    }
                    self.touch();
                }
                Action::ProjToggleHidden(p) => {
                    if !self.show_hidden.remove(&p) {
                        self.show_hidden.insert(p);
                    }
                }
                Action::ProjManage(p, tab) => {
                    self.manage_project = Some(p);
                    self.manage_tab = tab;
                    self.show_manage = true;
                    self.focus_manage = true;
                }
                Action::ProjColor(p, col) => {
                    if let Some(pr) = self.db.project_mut(p) {
                        pr.color = col;
                        pr.custom_color = None;
                    }
                    self.touch();
                }
                Action::ProjCustomColor(p, rgb) => {
                    if let Some(pr) = self.db.project_mut(p) {
                        pr.custom_color = Some(rgb);
                    }
                    self.touch();
                }
                Action::ProjHide(p) => {
                    if let Some(pr) = self.db.project_mut(p) {
                        pr.visible = false;
                    }
                    self.status = tr("창을 숨겼습니다. 관리 창의 ‘메모판’에서 다시 보이게 할 수 있습니다.").into();
                    self.touch();
                }
                Action::ProjPurge(p) => {
                    self.purge_files = true;
                    self.confirm = Some(Confirm::PurgeProject(p));
                }
                Action::NewProject => {
                    let id = self.new_project();
                    self.renaming = Some((id, String::new()));
                    self.rename_focus = true;
                    self.touch();
                }
                Action::Quit => self.quit(),
                Action::ExportMd(p) => {
                    if let Some(dir) = rfd::FileDialog::new().set_title(tr("내보낼 폴더 선택")).pick_folder() {
                        match self.export_md(p, &dir) {
                            Ok(path) => {
                                self.status = trf("내보냈습니다: {}", &[&path.display()]);
                                open_path(&path.to_string_lossy());
                            }
                            Err(e) => self.status = trf("내보내기 실패: {}", &[&e]),
                        }
                        self.show_manage = true;
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Board sticker windows (one borderless window per board)
    // ------------------------------------------------------------------
    /// Move one board to the upper left of the main screen (the i-th one slightly offset), with a sane size
    fn gather_board(&mut self, id: u64, i: usize) {
        let k = (i % 12) as f32;
        let pos = [60.0 + 36.0 * k, 60.0 + 36.0 * k];
        let Some(p) = self.db.project_mut(id) else { return };
        let mut size = p.size.unwrap_or([300.0, 380.0]);
        if !(size[0].is_finite() && size[1].is_finite()) || size[0] < 160.0 || size[1] < 60.0 || size[0] > 1600.0 || size[1] > 1400.0 {
            size = [300.0, 380.0];
        }
        p.pos = Some(pos);
        p.size = Some(size);
        let collapsed = p.collapsed;
        let shown = if collapsed { [size[0], HEADER_H] } else { size };
        self.win_init.insert(id, (pos, shown));
        self.snap_watch.remove(&id);
        self.pending_size.push((id, shown));
        self.raise_focus.insert(id);
    }

    /// Whether a saved window position/size is unusable (Windows reports minimized windows at -32000)
    fn bad_rect(pos: Option<[f32; 2]>, size: Option<[f32; 2]>) -> bool {
        let bad_pos = pos.map(|p| !(p[0].is_finite() && p[1].is_finite()) || p[0].abs() > 16000.0 || p[1].abs() > 16000.0).unwrap_or(false);
        let bad_size = size.map(|s| !(s[0].is_finite() && s[1].is_finite()) || s[0] < 40.0 || s[1] < 20.0 || s[0] > 12000.0 || s[1] > 12000.0).unwrap_or(false);
        bad_pos || bad_size
    }

    /// Whether the screen is being captured (waiting, selecting a region, GIF recording)
    fn capturing(&self) -> bool {
        self.cap_job.is_some() || self.cap_sel.is_some() || self.gif_wait.is_some() || self.gif_rec.as_ref().map(|r| r.tx.is_some()).unwrap_or(false)
    }

    fn project_windows(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        {
            let capturing = self.capturing();
            self.vis_cmd = (capturing != self.was_capturing).then_some(!capturing);
            self.was_capturing = capturing;
        }
        if self.notes_hidden {
            self.peek.clear();
            return;
        }
        let list = self.sorted_projects();
        // While capturing, hide the boards and the big editor (even pinned ones). Windows are created visible as usual
        // (same as v0.25); hide/show commands are sent only when the capture starts and ends
        for (i, pid) in list.into_iter().enumerate() {
            let mut p = self.db.project(pid).unwrap().clone();
            if !p.collapsed || !p.visible {
                self.peek.remove(&pid);
            }
            if !p.visible {
                self.win_init.remove(&pid);
                continue;
            }
            if !self.win_init.contains_key(&pid) && Self::bad_rect(p.pos, p.size) {
                self.gather_board(pid, i);
                self.touch();
            }
            let init = *self.win_init.entry(pid).or_insert_with(|| {
                let pos = p.pos.unwrap_or([120.0 + 40.0 * i as f32, 100.0 + 40.0 * i as f32]);
                let mut size = p.size.unwrap_or([300.0, 380.0]);
                if p.collapsed {
                    size[1] = HEADER_H;
                }
                (pos, size)
            });
            // A temporarily expanded board is drawn expanded (the saved state stays folded)
            if self.peek.contains_key(&pid) {
                p.collapsed = false;
            }
            let fresh = self.raised_at.map(|t| t.elapsed().as_millis() < 600).unwrap_or(false);
            let level = match self.db.settings.note_level {
                _ if self.lowered.contains_key(&pid) => egui::WindowLevel::AlwaysOnBottom,
                _ if p.always_top || self.pinned_top => egui::WindowLevel::AlwaysOnTop,
                _ if self.raised && fresh => egui::WindowLevel::AlwaysOnTop,
                NoteLevel::Top => egui::WindowLevel::AlwaysOnTop,
                _ if self.raised => egui::WindowLevel::Normal,
                NoteLevel::Desktop => egui::WindowLevel::AlwaysOnBottom,
                NoteLevel::Normal => egui::WindowLevel::Normal,
            };
            let builder = egui::ViewportBuilder::default()
                .with_title(format!("{} - matdol memo", p.name))
                .with_transparent(true)
                .with_decorations(false)
                .with_taskbar(false)
                .with_resizable(true)
                // Do not maximize when dragged to the top screen edge (Windows Snap)
                .with_maximize_button(false)
                .with_position(init.0)
                .with_inner_size(init.1)
                .with_min_inner_size([160.0, HEADER_H])
                .with_window_level(level)
                .with_icon(crate::tray::app_icon_data());
            let vp = egui::ViewportId::from_hash_of(("project", pid));
            ctx.show_viewport_immediate(vp, builder, |ui, _class| {
                if let Some(v) = self.vis_cmd {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Visible(v));
                }
                self.project_window(ui, &p, actions);
            });
        }
    }

    /// Whether a board is pinned above other windows (pin, or the window level setting)
    fn on_top(&self, p: &Project) -> bool {
        p.always_top || self.pinned_top || self.db.settings.note_level == NoteLevel::Top
    }

    /// Temporarily expanded board: fold again when the mouse leaves, switch to expanded if the content is pressed
    fn peek_tick(&mut self, ctx: &egui::Context, p: &Project, outer: Option<egui::Rect>) {
        let menu_open = self.menu.is_some();
        let Some(pk) = self.peek.get_mut(&p.id) else { return };
        // The content area without the title bar (buttons, moving) and the resize border
        let full = ctx.content_rect();
        let body = egui::Rect::from_min_max(egui::pos2(full.left() + 6.0, full.top() + 30.0), full.max - Vec2::splat(6.0));
        let (pressed, down) = ctx.input(|i| {
            let hit = i.pointer.any_pressed() && i.pointer.interact_pos().map(|q| body.contains(q)).unwrap_or(false);
            (hit, i.pointer.any_down())
        });
        pk.keep |= pressed;
        if pk.keep {
            // Switch after release so the layout does not change while the button is held
            if !down {
                self.peek.remove(&p.id);
                if let Some(pr) = self.db.project_mut(p.id) {
                    pr.collapsed = false;
                }
                self.touch();
                ctx.request_repaint();
            }
            return;
        }
        let ppp = ctx.pixels_per_point().max(0.5);
        let inside = match (outer, crate::capture::cursor_pos()) {
            (Some(r), Some((x, y))) => r.expand(4.0).contains(egui::pos2(x as f32 / ppp, y as f32 / ppp)),
            _ => ctx.input(|i| i.pointer.has_pointer()),
        };
        // Leave it alone while the window is still resizing after expanding, while dragging or while a context menu is open
        if inside || down || menu_open || pk.since.elapsed().as_millis() < 300 {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        } else {
            self.peek.remove(&p.id);
            let w = self.db.project(p.id).and_then(|pr| pr.size).unwrap_or([300.0, 380.0])[0];
            self.pending_size.push((p.id, [w, HEADER_H]));
            ctx.request_repaint();
        }
    }

    /// Temporarily lowered board: kept at the back, topmost again once the mouse leaves its area
    fn lower_tick(&mut self, ctx: &egui::Context, p: &Project, outer: Option<egui::Rect>) {
        let ppp = ctx.pixels_per_point().max(0.5);
        // Window area (screen pixels)
        let rect = outer.or(self.win_rects.get(&p.id).copied()).map(|r| egui::Rect::from_min_max((r.min.to_vec2() * ppp).to_pos2(), (r.max.to_vec2() * ppp).to_pos2()));
        if let Some(low) = self.lowered.get_mut(&p.id) {
            if low.hwnd.is_none() {
                let near = rect.map(|r| (r.min.x as i32, r.min.y as i32)).unwrap_or_default();
                low.hwnd = crate::zorder::find(&format!("{} - matdol memo", p.name), near);
            }
            let real = low.hwnd.and_then(crate::zorder::rect).map(|r| egui::Rect::from_min_size(egui::pos2(r[0] as f32, r[1] as f32), Vec2::new(r[2] as f32, r[3] as f32)));
            let inside = match (real.or(rect), crate::capture::cursor_pos()) {
                (Some(r), Some((x, y))) => r.expand(4.0).contains(egui::pos2(x as f32, y as f32)),
                _ => false,
            };
            low.entered |= inside;
            // Stay behind for 2 more seconds after the mouse leaves (restarted if it comes back)
            let lingering = if inside {
                low.left = None;
                false
            } else {
                low.entered && low.left.get_or_insert_with(Instant::now).elapsed() < LOWER_LINGER
            };
            // The context menu may extend outside the window: then wait until the mouse has entered and left once, or 4 seconds if it never enters
            if inside || lingering || (!low.entered && low.since.elapsed().as_secs() < 4) {
                if let Some(h) = low.hwnd {
                    crate::zorder::to_bottom(h);
                }
                ctx.request_repaint_after(std::time::Duration::from_millis(80));
            } else {
                let h = low.hwnd;
                self.lowered.remove(&p.id);
                self.relift.insert(p.id, (h, Instant::now() + std::time::Duration::from_millis(1000)));
                // The window level becomes "always on top" next frame
                ctx.request_repaint();
            }
        } else if let Some((h, until)) = self.relift.get(&p.id).copied() {
            if Instant::now() > until || !self.on_top(p) {
                self.relift.remove(&p.id);
            } else {
                if let Some(h) = h {
                    crate::zorder::to_top(h);
                }
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
    }

    fn project_window(&mut self, ui: &mut egui::Ui, p: &Project, actions: &mut Vec<Action>) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) {
            // Closing with Alt+F4 etc. only hides the window
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            actions.push(Action::ProjHide(p.id));
        }
        // When text is selected (not editing) and right-clicked, grab the text before the selection is cleared
        let vid = ctx.viewport_id();
        if let Some(g) = ctx.input(|i| match (i.viewport().inner_rect, i.pointer.latest_pos()) {
            (Some(r), Some(p)) if i.pointer.has_pointer() => Some(r.min + p.to_vec2()),
            _ => None,
        }) {
            self.last_ptr = Some(g);
        }
        let held = self.sel_last.lock().ok().map(|g| g.ctx_click.map(|(v, _)| v == vid).unwrap_or(false)).unwrap_or(false);
        if self.inline_edit.is_none() && (held || ctx.input(|i| i.pointer.secondary_pressed())) {
            let has = held || ctx.with_plugin(|s: &mut egui::text_selection::LabelSelectionState| s.has_selection()).unwrap_or(false);
            self.sel_text = if has { self.sel_last.lock().ok().and_then(|g| g.last.clone()) } else { None };
        }
        // Files dropped while not editing: link them to the selected note (or a new one) and append a reference to the body
        let editing_here = self.inline_edit.and_then(|id| self.db.memo(id)).map(|m| m.project == p.id).unwrap_or(false);
        if !editing_here {
            let dropped = take_dropped(&ctx);
            if !dropped.is_empty() {
                if let Some(pk) = self.peek.get_mut(&p.id) {
                    pk.keep = true;
                }
                let target = self.selected.filter(|id| self.db.memo(*id).map(|m| m.project == p.id && m.trashed.is_none() && !m.capture_box).unwrap_or(false));
                let id = target.unwrap_or_else(|| self.db.add_memo(p.id, None));
                if let Some(m) = self.db.memo_mut(id) {
                    let mut ins = String::new();
                    for path in &dropped {
                        if let Ok(label) = attach_link(m, path) {
                            ins.push_str(&format!("@{label} "));
                        }
                    }
                    if !m.body.is_empty() && !m.body.ends_with(char::is_whitespace) {
                        m.body.push(' ');
                    }
                    m.body.push_str(ins.trim_end());
                    m.updated = Local::now();
                }
                self.selected = Some(id);
                self.status = trf("{}개 연결됨 (원래 파일을 가리킴)", &[&dropped.len()]);
                self.touch();
            }
        }
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let r = ctx.content_rect().shrink(3.0);
            let pt = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new(("dropover", p.id))));
            pt.rect(r, 6.0, Color32::from_rgba_unmultiplied(60, 120, 230, 40), Stroke::new(2.0, Color32::from_rgb(60, 120, 230)), egui::StrokeKind::Inside);
            pt.text(r.center(), egui::Align2::CENTER_CENTER, tr("놓으면 연결로 첨부 (원래 파일을 가리킴)"), FontId::proportional(13.0), Color32::from_rgb(30, 70, 170));
        }
        // Collect this frame's body areas again (used to decide whether to intercept a right click to keep the selection)
        if let Ok(mut g) = self.sel_last.lock() {
            g.bodies.retain(|(v, _)| *v != vid);
        }
        // "Copy selection" in the menu copies this window's text selection (same as Ctrl+C)
        if self.copy_sel == Some(p.id) {
            self.copy_sel = None;
            ctx.input_mut(|i| i.events.push(egui::Event::Copy));
        }
        // Inline editing: clicking outside the edit box or switching to another program ends editing (the text is already saved)
        if let Some(eid) = self.inline_edit.filter(|e| self.db.memo(*e).map(|m| m.project == p.id).unwrap_or(false)) {
            let focused = ctx.input(|i| i.viewport().focused);
            if focused == Some(true) {
                self.inline_seen_focus = true;
            }
            let pressed_outside = ctx.input(|i| i.pointer.primary_pressed() || i.pointer.secondary_pressed())
                && match (ctx.input(|i| i.pointer.interact_pos()), self.inline_rect) {
                    // A press on a floating area such as the context menu does not count as outside
                    (Some(pos), Some(r)) => !r.contains(pos) && ctx.layer_id_at(pos).map(|l| l.order == egui::Order::Background).unwrap_or(true),
                    _ => false,
                };
            let busy = self.menu.is_some() || self.memo_settings.contains(&eid) || self.pw_prompt.is_some() || self.confirm.is_some() || self.capturing() || self.gif_setup.is_some();
            let left_app = focused == Some(false) && self.inline_seen_focus && !busy;
            if pressed_outside || left_app {
                self.close_editor(eid);
            }
        }
        if let Some(i) = self.pending_size.iter().position(|(id, _)| *id == p.id) {
            let (_, s) = self.pending_size.remove(i);
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(s[0], s[1])));
        }
        // Display scale x text zoom: converts window position/size (points) to screen pixels
        self.native_ppp = ctx.pixels_per_point();
        // Remember position/size
        let (outer, inner, minimized, monitor, maxed) = ctx.input(|i| {
            let v = i.viewport();
            (v.outer_rect, v.inner_rect, v.minimized.unwrap_or(false), v.monitor_size, v.maximized.unwrap_or(false) || v.fullscreen.unwrap_or(false))
        });
        // If it got maximized or fullscreen anyway, restore at once (and do not remember that size/position)
        if maxed {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
        }
        // Do not remember the position while minimized or hidden (Windows gives -32000)
        let outer = outer.filter(|o| !minimized && !self.capturing() && o.min.x.abs() < 16000.0 && o.min.y.abs() < 16000.0);
        let inner = inner.filter(|_| !minimized && !self.capturing() && !maxed);
        let outer = outer.filter(|_| !maxed);
        // Once at first show: if the window touches none of the screens (with a generous margin around the main one), move it on-screen
        if let (Some(o), Some(m)) = (outer, monitor) {
            if self.onscreen_checked.insert(p.id) {
                let area = egui::Rect::from_min_max(egui::pos2(-2.0 * m.x, -m.y), egui::pos2(3.0 * m.x, 2.0 * m.y));
                if !area.intersects(o.shrink(8.0)) {
                    self.gathered += 1;
                    self.gather_board(p.id, self.gathered);
                    self.touch();
                    return;
                }
            }
        }
        // Pinned board: Shift+left/right click anywhere = lower it for a moment
        if let Ok(mut g) = self.sel_last.lock() {
            g.tops.retain(|(v, _)| *v != vid);
            if self.on_top(p) {
                g.tops.push((vid, if editing_here { self.inline_rect } else { None }));
            }
            if g.low_click.contains(&vid) {
                g.low_click.retain(|v| *v != vid);
                actions.push(Action::ProjLower(p.id));
            }
        }
        self.lower_tick(&ctx, p, outer);
        self.peek_tick(&ctx, p, outer);
        if let Some(o) = outer {
            self.win_rects.insert(p.id, o);
            // Magnetic snapping: when a moved window rests (0.15 s), align it with nearby screen edges and other boards
            if self.db.settings.snap {
                // Snap only on moves (not when the left/top edge moved by resizing: the border would jitter)
                let resized = self.snap_watch.get(&p.id).map(|(r, _)| (r.size() - o.size()).length() > 0.5).unwrap_or(false);
                if resized {
                    self.snap_watch.insert(p.id, (o, None));
                }
                let moved = !resized && self.snap_watch.get(&p.id).map(|(r, _)| (r.min - o.min).length() > 0.5).unwrap_or(false);
                match self.snap_watch.get(&p.id).copied() {
                    _ if moved => {
                        self.snap_watch.insert(p.id, (o, Some(Instant::now())));
                        ctx.request_repaint_after(std::time::Duration::from_millis(160));
                    }
                    Some((_, Some(t))) if t.elapsed().as_millis() >= 150 && !ctx.input(|i| i.pointer.primary_down()) => {
                        self.snap_watch.insert(p.id, (o, None));
                        let monitor = ctx.input(|i| i.viewport().monitor_size);
                        let others: Vec<egui::Rect> = self
                            .db
                            .projects
                            .iter()
                            .filter(|q| q.id != p.id && q.visible && q.trashed.is_none())
                            .filter_map(|q| self.win_rects.get(&q.id).copied())
                            .collect();
                        if let Some(np) = snap_pos(o, monitor, &others, 14.0) {
                            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(np));
                        }
                    }
                    Some((_, Some(_))) => ctx.request_repaint_after(std::time::Duration::from_millis(60)),
                    None => {
                        self.snap_watch.insert(p.id, (o, None));
                    }
                    _ => {}
                }
            }
            let pos = [o.min.x.round(), o.min.y.round()];
            if p.pos != Some(pos) {
                self.db.project_mut(p.id).unwrap().pos = Some(pos);
                self.touch();
            }
        }
        if let Some(r) = inner {
            let size = [r.width().round(), r.height().round()];
            if !p.collapsed && r.height() > HEADER_H + 20.0 && p.size != Some(size) {
                self.db.project_mut(p.id).unwrap().size = Some(size);
                self.touch();
            }
        }

        if ctx.input(|i| i.pointer.primary_pressed()) {
            self.menu = None;
        }
        if self.focus_project == Some(p.id) || self.raise_focus.remove(&p.id) {
            if self.focus_project == Some(p.id) {
                self.focus_project = None;
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if ctx.input(|i| i.viewport().focused) == Some(true) {
            self.frame_focus = true;
        }
        let fill = project_fill(p);
        let edge = darker(fill, 0.75);
        let show_hidden = self.show_hidden.contains(&p.id);
        let _hidden_count = self.db.memos.iter().filter(|m| m.project == p.id && m.trashed.is_none() && !m.visible).count();

        // Opacity: background and notes use the chosen value; title text and slider never go below 60% so they can be found again
        let op = p.opacity.clamp(0.1, 1.0);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(egui::Margin { left: 6, right: 6, top: 4, bottom: 4 }))
            .show(ui, |ui| {
                // Background: top and left = chosen color, slightly left of the bottom right corner = a darker shade of it
                let full = ui.ctx().content_rect();
                paint_gradient(ui.painter(), full, fill.gamma_multiply(op), darker(fill, 0.64).gamma_multiply(op));
                ui.painter().rect_stroke(full, 0.0, Stroke::new(1.0, edge.gamma_multiply(op.max(0.5))), egui::StrokeKind::Inside);
                // ---- Title bar: drag to move, double click to rename, right click for the menu
                // Board with a hidden title bar: only a thin strip at the top; hovering it overlays the title bar on the content
                let peeking = self.peek.contains_key(&p.id);
                let hide = p.hide_title && !p.collapsed && !peeking && !matches!(&self.renaming, Some((rid, _)) if *rid == p.id);
                let top = ui.max_rect().top();
                let near_top = ctx.input(|i| i.pointer.hover_pos()).map(|q| q.y - top < if self.hdr_peek.contains(&p.id) { 30.0 } else { 7.0 }).unwrap_or(false);
                let menu_here = matches!(self.menu.as_ref().map(|m| m.kind), Some(MenuKind::Project(x)) if x == p.id);
                let peek = hide && (near_top || menu_here);
                if peek {
                    self.hdr_peek.insert(p.id);
                } else {
                    self.hdr_peek.remove(&p.id);
                }
                let strip = if hide {
                    // Thin strip: drag = move window, double click = always show the title bar again, right click = menu
                    let (sr, sresp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 5.0), Sense::click_and_drag());
                    let dc = darker(fill, 0.6).gamma_multiply(0.6);
                    for k in -2..=2 {
                        ui.painter().circle_filled(egui::pos2(sr.center().x + k as f32 * 6.0, sr.center().y), 1.2, dc);
                    }
                    Some(sresp)
                } else {
                    None
                };
                let hdr_builder = if peek {
                    let r = egui::Rect::from_min_size(egui::pos2(ui.max_rect().left(), top - 1.0), Vec2::new(ui.max_rect().width(), 26.0));
                    UiBuilder::new().id_salt(("hdr", p.id)).sense(Sense::click_and_drag()).layer_id(egui::LayerId::new(egui::Order::Foreground, Id::new(("hdrfg", p.id)))).max_rect(r)
                } else {
                    UiBuilder::new().id_salt(("hdr", p.id)).sense(Sense::click_and_drag())
                };
                let draw_header = |this: &mut Self, ui: &mut egui::Ui, actions: &mut Vec<Action>| {
                        if peek {
                            ui.painter().rect_filled(ui.max_rect().expand2(Vec2::new(6.0, 0.0)), 0.0, fill);
                            ui.painter().line_segment([ui.max_rect().left_bottom() - Vec2::new(6.0, 0.0), ui.max_rect().right_bottom() + Vec2::new(6.0, 0.0)], Stroke::new(1.0, edge));
                        }
                        ui.set_opacity(op.max(0.6));
                        ui.horizontal(|ui| {
                            ui.set_min_height(24.0);
                            // Far left: always-on-top pin (gray = normal, black = pinned). Click to toggle
                            let (pr, presp) = ui.allocate_exact_size(egui::vec2(16.0, 20.0), Sense::click());
                            let hov = presp.hovered();
                            paint_pin(ui.painter(), pr, p.always_top, hov);
                            if presp.secondary_clicked() && this.on_top(p) {
                                actions.push(Action::ProjLower(p.id));
                            }
                            header_tip(&presp, if p.always_top { tr("고정 해제 (우클릭 = 잠깐 뒤로 내리기)") } else { tr("항상 위에 고정하기") });
                            if presp.clicked() {
                                actions.push(Action::ProjToggleTop(p.id));
                            }
                            let arrow = if p.collapsed { "▶" } else { "▼" };
                            let tip = if peeking {
                                tr("잠시 펼친 상태 (누르면 계속 펼쳐 두기)")
                            } else if p.collapsed {
                                tr("펼치기 (우클릭 = 잠시 펼치기)")
                            } else {
                                tr("접기")
                            };
                            // The triangle is blue while temporarily expanded
                            let (arrow_col, arrow_hot) = if peeking { (HOVER_INK, darker(HOVER_INK, 0.7)) } else { (darker(fill, 0.45), HOVER_INK) };
                            let aresp = glyph_button(ui, arrow, 11.0, arrow_col, arrow_hot);
                            header_tip(&aresp, tip);
                            if aresp.clicked() {
                                actions.push(Action::ProjToggleCollapse(p.id));
                            }
                            if aresp.secondary_clicked() && p.collapsed {
                                actions.push(Action::ProjPeek(p.id));
                            }
                            let mut renamed = false;
                            if let Some((rid, buf)) = &mut this.renaming {
                                if *rid == p.id {
                                    renamed = true;
                                    if std::mem::take(&mut this.rename_focus) {
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                                    }
                                    let r = ui.add(egui::TextEdit::singleline(buf).hint_text(p.name.as_str()).desired_width(ui.available_width() - 30.0).font(FontId::proportional(14.0)));
                                    if !r.has_focus() && !r.lost_focus() {
                                        r.request_focus();
                                    }
                                    if r.lost_focus() {
                                        // Esc = cancel: keep the original name (Enter or clicking elsewhere = rename)
                                        let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
                                        let name = buf.trim().to_string();
                                        if !cancel && !name.is_empty() {
                                            this.db.project_mut(p.id).unwrap().name = name;
                                            this.touch();
                                        }
                                        this.renaming = None;
                                    }
                                }
                            }
                            if !renamed {
                                ui.add(egui::Label::new(RichText::new(&p.name).strong().size(14.0).color(Color32::from_gray(40))).selectable(false).truncate());
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let nresp = glyph_button(ui, "＋", 15.0, darker(fill, 0.45), HOVER_INK);
                                header_tip(&nresp, tr("새 메모 (빈 곳 더블클릭, Ctrl+N)"));
                                if nresp.clicked() {
                                    actions.push(Action::AddRoot(p.id));
                                }
                                // Hide / always show the title bar: small chevron (︿ = hide, ﹀ = always show)
                                if !p.collapsed {
                                    let (cr, cresp) = ui.allocate_exact_size(Vec2::new(14.0, 20.0), Sense::click());
                                    let col = if cresp.hovered() { HOVER_INK } else { darker(fill, 0.5) };
                                    let cc = cr.center();
                                    let (a, b) = if p.hide_title { (-2.5, 2.5) } else { (2.5, -2.5) };
                                    ui.painter().line_segment([cc + Vec2::new(-4.5, a), cc + Vec2::new(0.0, b)], Stroke::new(1.5, col));
                                    ui.painter().line_segment([cc + Vec2::new(0.0, b), cc + Vec2::new(4.5, a)], Stroke::new(1.5, col));
                                    header_tip(&cresp, if p.hide_title { tr("제목줄 늘 보이기") } else { tr("제목줄 감추기 (맨 위에 마우스를 대면 잠깐 보임)") });
                                    if cresp.clicked() {
                                        actions.push(Action::ProjToggleTitle(p.id));
                                    }
                                }
                                // Opacity slider (10-100% in 5% steps)
                                let mut pct = (op * 100.0 / 5.0).round() * 5.0;
                                // The number is drawn after we know whether the mouse is on the slider (only reserve the space now)
                                let pct_text = ui.painter().layout_no_wrap(format!("{pct:.0}%"), FontId::proportional(11.0), Color32::PLACEHOLDER);
                                let (pct_rect, _) = ui.allocate_exact_size(pct_text.size(), Sense::hover());
                                ui.spacing_mut().slider_width = 50.0;
                                let old_style = ui.style().clone();
                                let w = &mut ui.visuals_mut().widgets;
                                w.hovered.fg_stroke = Stroke::new(1.5, HOVER_INK);
                                w.active.fg_stroke = Stroke::new(1.5, HOVER_INK);
                                let r = ui.add(egui::Slider::new(&mut pct, 10.0..=100.0).step_by(5.0).show_value(false));
                                ui.set_style(old_style);
                                let hot = r.hovered() || r.dragged();
                                ui.painter().galley_with_override_text_color(pct_rect.min, pct_text, if hot { HOVER_INK } else { darker(fill, 0.4) });
                                header_tip(&r, tr("창 불투명도"));
                                if r.changed() {
                                    this.db.project_mut(p.id).unwrap().opacity = pct / 100.0;
                                    this.db.settings.last_opacity = Some(pct / 100.0);
                                    this.touch();
                                }
                                if p.collapsed {
                                    this.collapsed_dots(ui, p, actions);
                                }
                            });
                        });
                };
                let header = if hide && !peek {
                    strip.clone().unwrap()
                } else if peek {
                    let mut child = ui.new_child(hdr_builder);
                    draw_header(self, &mut child, actions);
                    child.response()
                } else {
                    ui.scope_builder(hdr_builder, |ui| draw_header(self, ui, actions)).response
                };
                // Hidden title bar: double click the strip (.....) or the peeking title bar to show it permanently again
                let strip_dc = strip.as_ref().map(|sr| sr.double_clicked()).unwrap_or(false);
                if header.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if hide && (strip_dc || header.double_clicked()) {
                    actions.push(Action::ProjToggleTitle(p.id));
                } else if header.double_clicked() && !matches!(&self.renaming, Some((rid, _)) if *rid == p.id) {
                    // Double click the title = fold/expand (rename via the context menu or F2)
                    actions.push(Action::ProjToggleCollapse(p.id));
                }
                if header.secondary_clicked() {
                    self.open_menu(&ctx, MenuKind::Project(p.id));
                }
                if p.collapsed {
                    return;
                }
                let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(1.0, edge));

                // Notes folded into bottom tags (side by side at the bottom). Drag to reorder
                let docked: Vec<u64> = {
                    // Tag order = order in the board (moving a tag changes the board order too)
                    self.db.display_order(p.id).into_iter().filter(|id| self.db.memo(*id).map(|m| m.docked && !m.empty_capture_box()).unwrap_or(false)).collect()
                };
                const DOCK_H: f32 = 22.0;
                const DOCK_GAP: f32 = 4.0;
                const DOCK_LEAD: f32 = 16.0; // Fold/expand cell at the left of the row
                // Padding left (pointed end + hole) and right of the tag text
                const TAG_PAD_L: f32 = 14.0;
                const TAG_PAD_R: f32 = 3.0;
                let dock_font = FontId::proportional(11.5);
                let dock_avail = ui.available_width();
                // Per tag (id, shown text, width, full title): the width is fixed, showing as many characters as fit
                const TAG_W: f32 = 88.0;
                let tags: Vec<(u64, String, f32, String)> = docked
                    .iter()
                    .filter_map(|id| self.db.memo(*id))
                    .map(|m| {
                        let full = Db::short_title(m);
                        let room = TAG_W - TAG_PAD_L - TAG_PAD_R;
                        let chars: Vec<char> = full.chars().collect();
                        let mut n = chars.len();
                        let mut shown = full.clone();
                        while n > 0 && ui.painter().layout_no_wrap(shown.clone(), dock_font.clone(), Color32::BLACK).size().x > room {
                            n -= 1;
                            shown = chars[..n].iter().collect::<String>().trim_end().to_string();
                        }
                        (m.id, shown, TAG_W, full)
                    })
                    .collect();
                // Compute the row wrapping in advance (needed to divide the window height)
                let mut tag_pos: Vec<(usize, f32)> = vec![];
                let mut dock_rows = 1usize;
                {
                    let mut x = DOCK_LEAD;
                    for (_, _, w, _) in &tags {
                        if x + w > dock_avail && x > DOCK_LEAD {
                            dock_rows += 1;
                            x = DOCK_LEAD;
                        }
                        tag_pos.push((dock_rows - 1, x));
                        x += w + DOCK_GAP;
                    }
                }
                let dock_h = if docked.is_empty() { 0.0 } else if p.dock_hidden { 20.0 } else { dock_rows as f32 * (DOCK_H + DOCK_GAP) + 4.0 };

                // ---- Note list (right click on empty space = board menu)
                let body = ui
                    .scope_builder(UiBuilder::new().id_salt(("body", p.id)).sense(Sense::click()), |ui| {
                        ui.set_opacity(op);
                        let mut sa = egui::ScrollArea::vertical().auto_shrink(false).max_height((ui.available_height() - dock_h).max(0.0));
                        if let Some(to) = ui.ctx().data_mut(|d| d.remove_temp::<f32>(Id::new(("board_scroll_to", p.id)))) {
                            sa = sa.vertical_scroll_offset(to);
                        }
                        let so = sa.show(ui, |ui| {
                            let mut rows = vec![];
                            self.collect_rows(p.id, None, 0, show_hidden, &mut rows);
                            if rows.is_empty() {
                                ui.add_space(8.0);
                                ui.label(RichText::new(tr("＋ 를 눌러 메모를 추가하세요")).weak());
                            }
                            let mut prev_group: Option<Option<u64>> = None;
                            self.row_rects.clear();
                            for row in rows {
                                let m = self.db.memo(row.id).unwrap().clone();
                                if let Some(pg) = prev_group {
                                    if pg != m.group {
                                        // Divider where the group changes
                                        ui.add_space(1.0);
                                        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 3.0), Sense::hover());
                                        ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(1.5, edge));
                                        ui.add_space(1.0);
                                    }
                                }
                                prev_group = Some(m.group);
                                self.memo_row(ui, &m, &row, actions);
                            }
                            let cur = std::mem::take(&mut self.row_rects);
                            self.row_prev.insert(p.id, cur);
                            ui.add_space(16.0);
                        });
                        // More notes below (or above): fade the edge + show "▾ N more" (click to scroll down)
                        let view = so.inner_rect;
                        let rows = self.row_prev.get(&p.id).cloned().unwrap_or_default();
                        let below = rows.iter().filter(|(_, r, d)| { let _ = d; true } && r.top() > view.bottom() - 6.0).count();
                        let more_below = so.content_size.y - so.state.offset().y > view.height() + 20.0;
                        let more_above = so.state.offset().y > 4.0;
                        let pt = ui.painter().with_clip_rect(view);
                        let bg = fill.gamma_multiply(op);
                        let fade = |top: bool| {
                            let h = 22.0;
                            let r = if top { egui::Rect::from_min_size(view.min, Vec2::new(view.width(), h)) } else { egui::Rect::from_min_max(egui::pos2(view.left(), view.bottom() - h), view.max) };
                            let mut mesh = egui::Mesh::default();
                            let (c0, c1) = if top { (bg, bg.gamma_multiply(0.0)) } else { (bg.gamma_multiply(0.0), bg) };
                            mesh.colored_vertex(r.left_top(), c0);
                            mesh.colored_vertex(r.right_top(), c0);
                            mesh.colored_vertex(r.left_bottom(), c1);
                            mesh.colored_vertex(r.right_bottom(), c1);
                            mesh.add_triangle(0, 1, 2);
                            mesh.add_triangle(1, 3, 2);
                            pt.add(egui::Shape::mesh(mesh));
                        };
                        if more_above {
                            fade(true);
                        }
                        if more_below {
                            fade(false);
                            let label = if below > 0 { trf("{}개 더", &[&below]) } else { tr("더 있음").to_string() };
                            let g = ui.painter().layout_no_wrap(label, FontId::proportional(11.0), Color32::WHITE);
                            let br = egui::Rect::from_center_size(egui::pos2(view.center().x, view.bottom() - 11.0), g.size() + Vec2::new(26.0, 4.0));
                            let bresp = ui.interact(br, Id::new(("more_below", p.id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                            let c = if bresp.hovered() { Color32::from_rgb(40, 120, 230) } else { Color32::from_rgba_unmultiplied(60, 70, 90, 190) };
                            pt.rect_filled(br, 8.0, c);
                            // Drawn by hand because the font may lack ▾
                            let tc = egui::pos2(br.left() + 10.0, br.center().y);
                            pt.add(egui::Shape::convex_polygon(vec![tc + Vec2::new(-3.5, -2.0), tc + Vec2::new(3.5, -2.0), tc + Vec2::new(0.0, 2.5)], Color32::WHITE, Stroke::NONE));
                            pt.galley(egui::pos2(br.left() + 17.0, br.center().y - g.size().y / 2.0), g, Color32::WHITE);
                            if bresp.clicked() {
                                let to = (so.state.offset().y + view.height() * 0.8).min((so.content_size.y - view.height()).max(0.0));
                                ui.ctx().data_mut(|d| d.insert_temp(Id::new(("board_scroll_to", p.id)), to));
                            }
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
                        }
                    })
                    .response;
                if body.clicked() {
                    self.selected = None;
                    self.inline_edit = None;
                }
                // Double click on empty space = new note
                if body.double_clicked() {
                    actions.push(Action::AddRoot(p.id));
                }
                if body.secondary_clicked() {
                    self.open_menu(&ctx, MenuKind::Project(p.id));
                }
                if !docked.is_empty() {
                    ui.add_space(2.0);
                    ui.set_opacity(op.max(0.6));
                    let rows_h = if p.dock_hidden { 16.0 } else { dock_rows as f32 * (DOCK_H + DOCK_GAP) - DOCK_GAP };
                    let (area, _) = ui.allocate_exact_size(Vec2::new(dock_avail, rows_h), Sense::hover());
                    // Far left: fold/expand the tag row
                    let tr_ = egui::Rect::from_min_size(area.min, Vec2::new(12.0, if p.dock_hidden { 16.0 } else { DOCK_H }));
                    let tresp = ui.interact(tr_, Id::new(("dock_toggle", p.id)), Sense::click());
                    let col = if tresp.hovered() { Color32::from_rgb(30, 110, 235) } else { Color32::from_gray(110) };
                    let cc = tr_.center();
                    let pts = if p.dock_hidden { vec![cc + Vec2::new(-2.0, -4.0), cc + Vec2::new(3.0, 0.0), cc + Vec2::new(-2.0, 4.0)] } else { vec![cc + Vec2::new(-4.0, -2.0), cc + Vec2::new(4.0, -2.0), cc + Vec2::new(0.0, 3.0)] };
                    ui.painter().add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
                    let tip = if p.dock_hidden { trf("바닥 단추 {}개 보이기", &[&docked.len()]) } else { tr("바닥 단추 줄 접기").to_string() };
                    if tresp.on_hover_text(tip).clicked() {
                        actions.push(Action::ProjDockHidden(p.id, !p.dock_hidden));
                    }
                    if p.dock_hidden {
                        ui.painter().text(egui::pos2(tr_.right() + 4.0, tr_.center().y), egui::Align2::LEFT_CENTER, format!("{}", docked.len()), FontId::proportional(11.0), Color32::from_gray(120));
                    } else {
                        let rect_of = |k: usize| -> egui::Rect {
                            let (row, x) = tag_pos[k];
                            egui::Rect::from_min_size(egui::pos2(area.left() + x, area.top() + row as f32 * (DOCK_H + DOCK_GAP)), Vec2::new(tags[k].2, DOCK_H))
                        };
                        let drag_id = Id::new(("dock_drag", p.id));
                        let mut dragging: Option<(usize, Vec2)> = ui.data(|d| d.get_temp(drag_id));
                        let pointer = ui.ctx().input(|i| i.pointer.interact_pos());
                        let mut drop_to: Option<usize> = None;
                        for (k, (id, shown, _, full_t)) in tags.iter().enumerate() {
                            let Some(m) = self.db.memo(*id) else { continue };
                            let mut fill = self.memo_fill(m);
                            if fill.a() < 255 {
                                fill = Color32::WHITE;
                            }
                            let r = rect_of(k);
                            let resp = ui.interact(r, Id::new(("dock_tag", *id)), Sense::click_and_drag());
                            if resp.drag_started() {
                                if let Some(pp) = pointer {
                                    dragging = Some((k, r.min - pp));
                                }
                            }
                            let is_drag = dragging.map(|(d, _)| d == k).unwrap_or(false) && resp.dragged();
                            if is_drag {
                                // The dragged tag leaves only a faint trace and is drawn at the mouse
                                ui.painter().rect_stroke(r.shrink2(Vec2::new(1.0, 2.0)), 3.0, Stroke::new(1.0, Color32::from_gray(170)), egui::StrokeKind::Inside);
                                if let (Some(pp), Some((_, off))) = (pointer, dragging) {
                                    let fr = egui::Rect::from_min_size(pp + off, r.size());
                                    let lp = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new(("dock_float", p.id))));
                                    paint_tag(&lp, fr, fill, true, shown, &dock_font);
                                }
                                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                                ui.ctx().request_repaint();
                            } else {
                                paint_tag(ui.painter(), r, fill, resp.hovered() && dragging.is_none(), shown, &dock_font);
                            }
                            if resp.drag_stopped() {
                                if let Some((from, _)) = dragging {
                                    drop_to = Some(from);
                                }
                            }
                            if dragging.is_none() {
                                let resp = resp.on_hover_text(trf("{}\n더블클릭하면 제자리로, 끌면 순서 바꾸기", &[full_t]));
                                if resp.double_clicked() {
                                    actions.push(Action::MemoDock(*id, false));
                                }
                                if resp.secondary_clicked() {
                                    self.open_menu(&ctx, MenuKind::Memo(*id));
                                }
                            }
                        }
                        // Drop position: decided by which half (front/back) of which tag the mouse is on
                        let slot = |pp: egui::Pos2| -> usize {
                            let mut best = tags.len();
                            for k in 0..tags.len() {
                                let r = rect_of(k);
                                let row_top = r.top() - DOCK_GAP / 2.0;
                                let row_bot = r.bottom() + DOCK_GAP / 2.0;
                                let in_row = pp.y >= row_top && pp.y < row_bot;
                                let above = pp.y < row_top;
                                if above || (in_row && pp.x < r.center().x) {
                                    best = k;
                                    break;
                                }
                            }
                            best
                        };
                        if let (Some((from, _)), Some(pp)) = (dragging, pointer) {
                            if drop_to.is_none() {
                                let to = slot(pp);
                                if to != from && to != from + 1 {
                                    // Blue vertical line at the insertion point
                                    let x = if to < tags.len() { rect_of(to).left() - DOCK_GAP / 2.0 } else { rect_of(tags.len() - 1).right() + DOCK_GAP / 2.0 };
                                    let rr = if to < tags.len() { rect_of(to) } else { rect_of(tags.len() - 1) };
                                    ui.painter().vline(x, rr.y_range(), Stroke::new(2.0, Color32::from_rgb(40, 120, 230)));
                                }
                            }
                        }
                        if let Some(from) = drop_to {
                            if let Some(pp) = pointer {
                                let to = slot(pp);
                                if to != from && to != from + 1 {
                                    let mut ids: Vec<u64> = tags.iter().map(|t| t.0).collect();
                                    let id = ids.remove(from);
                                    let to = if to > from { to - 1 } else { to };
                                    ids.insert(to.min(ids.len()), id);
                                    actions.push(Action::DockOrder(ids));
                                }
                            }
                            dragging = None;
                        }
                        if dragging.is_some() && !ui.ctx().input(|i| i.pointer.any_down()) {
                            dragging = None;
                        }
                        ui.data_mut(|d| match dragging {
                            Some(v) => {
                                d.insert_temp(drag_id, v);
                            }
                            None => {
                                d.remove::<(usize, Vec2)>(drag_id);
                            }
                        });
                    }
                }
            });

        // ---- Resizing: four edges and four corners (all windows look the same)
        crate::chrome::edge_resize(ui, Id::new(("board", p.id)), 28.0, !p.collapsed);

        // Ctrl+N, Ctrl++ = new note (when this window has focus)
        if ctx.input(|i| i.viewport().focused) == Some(true) {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
                actions.push(Action::Help);
            }
            if ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F2)) {
                actions.push(Action::ProjRename(p.id));
            }
            let new = ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)
                    || i.consume_key(egui::Modifiers::COMMAND, egui::Key::Plus)
                    || i.consume_key(egui::Modifiers::COMMAND, egui::Key::Equals)
                    || i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Equals)
                    || i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Plus)
            });
            if new {
                actions.push(Action::AddRoot(p.id));
            }
        }
        if self.selected.and_then(|s| self.db.memo(s)).map(|m| m.project == p.id).unwrap_or(false) {
            self.keyboard(&ctx, actions);
        }
    }

    /// Fold a board (no change if already folded)
    fn fold_board(&mut self, p: u64) {
        if let Some(pr) = self.db.project_mut(p) {
            if !pr.collapsed {
                pr.collapsed = true;
                let size = pr.size.unwrap_or([300.0, 380.0]);
                self.pending_size.push((p, [size[0], HEADER_H]));
                self.touch();
            }
        }
    }

    /// New board: inherits the most recently chosen opacity
    fn new_project(&mut self) -> u64 {
        // The last adjusted value, or the default 80%
        let op = self.db.settings.last_opacity.unwrap_or(0.8);
        let id = self.db.add_project(&tr("새 메모판"));
        self.db.project_mut(id).unwrap().opacity = op.clamp(0.1, 1.0);
        self.touch();
        id
    }

    fn open_menu(&mut self, ctx: &egui::Context, kind: MenuKind) {
        let (local, inner) = ctx.input(|i| (i.pointer.interact_pos(), i.viewport().inner_rect));
        let pos = match (local, inner) {
            (Some(l), Some(r)) => r.min + l.to_vec2(),
            _ => egui::pos2(200.0, 200.0),
        };
        self.menu_seq += 1;
        self.menu = Some(PopMenu { kind, pos, seq: self.menu_seq, seen_focus: false, height: 300.0, width: 240.0, frames: 0, area: screen_area(ctx.pixels_per_point(), pos) });
    }

    fn menu_window(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let Some(pm) = &self.menu else { return };
        let (kind, pos, seq, height, width, area) = (pm.kind, pm.pos, pm.seq, pm.height, pm.width, pm.area);
        // Close when the menu's target is gone
        let valid = match kind {
            MenuKind::Project(p) => self.db.project(p).map(|p| p.trashed.is_none()).unwrap_or(false),
            MenuKind::Memo(m) | MenuKind::Editor(m) => self.db.memo(m).map(|m| m.trashed.is_none()).unwrap_or(false),
        };
        if !valid {
            self.menu = None;
            return;
        }
        let builder = egui::ViewportBuilder::default()
            .with_title("menu")
            .with_decorations(false)
            .with_taskbar(false)
            .with_resizable(false)
            .with_position(pos)
            .with_inner_size([width, height])
            .with_window_level(egui::WindowLevel::AlwaysOnTop);
        let before = actions.len();
        let mut close = false;
        let mut new_size: Option<Vec2> = None;
        let mut mon_h: Option<f32> = None;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of(("menu", seq)), builder, |ui, _class| {
            let vctx = ui.ctx().clone();
            mon_h = vctx.input(|i| i.viewport().monitor_size).map(|m| m.y);
            if vctx.input(|i| i.viewport().focused) == Some(true) {
                self.frame_focus = true;
            }
            let pm = self.menu.as_mut().unwrap();
            pm.frames += 1;
            if pm.frames == 2 {
                vctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            match vctx.input(|i| i.viewport().focused) {
                Some(true) => pm.seen_focus = true,
                Some(false) if pm.seen_focus => close = true,
                _ => {}
            }
            if vctx.input(|i| i.key_pressed(egui::Key::Escape) || i.viewport().close_requested()) {
                close = true;
            }
            let first = pm.frames <= 3;
            let r = egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(Color32::from_gray(250)).stroke(Stroke::new(1.0, Color32::from_gray(160))).inner_margin(6))
                .show(ui, |ui| {
                    ui.style_mut().spacing.button_padding = Vec2::new(6.0, 2.0);
                    // Prevent wrapping and fit the window width to the measured content width
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    // A menu taller than the screen (enlarged text or a low screen) scrolls
                    // (always from the top, not from where it was scrolled last time)
                    let mut sa = egui::ScrollArea::vertical().id_salt("menu_scroll");
                    if first {
                        sa = sa.vertical_scroll_offset(0.0);
                    }
                    sa.show(ui, |ui| ui.vertical(|ui| {
                        ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                        ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
                        match kind {
                            MenuKind::Project(pid) => {
                                let p = self.db.project(pid).unwrap().clone();
                                let hidden_count = self.db.memos.iter().filter(|m| m.project == pid && m.trashed.is_none() && !m.visible).count();
                                project_menu(ui, &p, hidden_count, self.show_hidden.contains(&pid), self.db.settings.last_capture.is_some(), self.db.settings.capture_delay, actions);
                            }
                            MenuKind::Memo(mid) | MenuKind::Editor(mid) => {
                                let m = self.db.memo(mid).unwrap().clone();
                                let info = MemoMenuInfo {
                                    has_children: !self.db.children(m.project, Some(mid)).is_empty(),
                                    groups: self.db.project(m.project).map(|p| p.groups.clone()).unwrap_or_default(),
                                    has_sel: self.sel_text.is_some(),
                                    editing: matches!(kind, MenuKind::Editor(_)) || self.inline_edit == Some(mid) || self.editors.contains(&mid),
                                    inline: self.inline_edit == Some(mid),
                                    char_limit: self.db.settings.char_limit,
                                    has_last_capture: self.db.settings.last_capture.is_some(),
                                    capture_delay: self.db.settings.capture_delay,
                                    default_font: self.db.settings.default_font,
                                };
                                memo_menu(ui, &m, &info, actions);
                            }
                        }
                    })
                    .response
                    .rect
                    .size())
                    .inner
                });
            let limit = area.map(|a| a.height()).or(mon_h).unwrap_or(f32::INFINITY) - 8.0;
            let want_h = (r.inner.y + 14.0).min(limit.max(120.0));
            let want_w = (r.inner.x + 16.0).clamp(120.0, 520.0);
            if (want_h - height).abs() > 1.0 || (want_w - width).abs() > 1.0 {
                new_size = Some(Vec2::new(want_w, want_h));
            }
        });
        if let Some(sz) = new_size {
            if let Some(pm) = self.menu.as_mut() {
                pm.height = sz.y;
                pm.width = sz.x;
                ctx.send_viewport_cmd_to(egui::ViewportId::from_hash_of(("menu", seq)), egui::ViewportCommand::InnerSize(sz));
            }
        }
        // Move inside if it overflows the right/bottom of the monitor it was opened on
        if let (Some(a), Some(pm)) = (area, self.menu.as_mut()) {
            let to = keep_inside(pm.pos, Vec2::new(pm.width, pm.height), a);
            if (to - pm.pos).length() > 1.0 {
                pm.pos = to;
                ctx.send_viewport_cmd_to(egui::ViewportId::from_hash_of(("menu", seq)), egui::ViewportCommand::OuterPosition(to));
            }
        } else if let (Some(mh), Some(pm)) = (mon_h, self.menu.as_mut()) {
            // If the monitor area is unknown, only adjust vertically
            let bottom = mh - 8.0;
            if pm.pos.y + pm.height > bottom && pm.pos.y < mh {
                let ny = (bottom - pm.height).max(0.0);
                if (ny - pm.pos.y).abs() > 1.0 {
                    pm.pos.y = ny;
                    ctx.send_viewport_cmd_to(egui::ViewportId::from_hash_of(("menu", seq)), egui::ViewportCommand::OuterPosition(pm.pos));
                }
            }
        }
        // Custom colors from the rainbow button are chosen by dragging, so the menu stays open
        if close || actions[before..].iter().any(|a| !matches!(a, Action::ProjCustomColor(..) | Action::MemoBgCustom(..) | Action::CaptureDelay(..))) {
            self.menu = None;
        }
    }

    /// Folded board: the first letter of each note title in a circle of the note's background color
    fn collapsed_dots(&self, ui: &mut egui::Ui, p: &Project, actions: &mut Vec<Action>) {
        let mut ids = self.db.shown_order(p.id);
        ids.retain(|id| self.db.memo(*id).map(|m| m.visible && !m.is_blank()).unwrap_or(false));
        let fit = (((ui.available_width() - 60.0) / 21.0).max(1.0)) as usize;
        let (shown, more) = if ids.len() > fit { (&ids[..fit.saturating_sub(1)], ids.len() - fit + 1) } else { (&ids[..], 0) };
        if more > 0 {
            ui.label(RichText::new(format!("+{more}")).small().weak());
        }
        // Right-to-left layout, so draw from the last one to show them in order
        for id in shown.iter().rev() {
            let m = self.db.memo(*id).unwrap();
            let mut fill = self.memo_fill(m);
            if fill.a() < 255 {
                fill = Color32::WHITE;
            }
            let locked = m.mode == ViewMode::Locked && !self.unlocked.contains(id);
            // A note with only an attachment has no first letter: '@', as attachments are quoted in text
            let no_text = Db::short_title(m) == tr("(빈 메모)");
            let ch: String = if locked { "•".into() } else if no_text { "@".into() } else { Db::short_title(m).chars().next().map(|c| c.to_string()).unwrap_or_default() };
            let fc = m.styles.first().map(|r| r.c).unwrap_or(m.base_style().0);
            let text_color = if m.capture_box { capbox::INK } else { c(TEXT_COLORS[(fc as usize).min(TEXT_COLORS.len() - 1)].1) };
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(19.0), Sense::click());
            let hot = resp.hovered();
            ui.painter().circle(rect.center(), 9.0, fill, Stroke::new(if hot { 1.8 } else { 1.0 }, if hot { Color32::from_rgb(30, 110, 235) } else { darker(fill, 0.6) }));
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            if resp.clicked() {
                actions.push(Action::Reveal(*id));
            }
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, ch, FontId::proportional(11.0), text_color);
            if !locked {
                header_tip(&resp, &Db::short_title(m));
            }
        }
    }

    fn memo_row(&mut self, ui: &mut egui::Ui, m: &Memo, row: &Row, actions: &mut Vec<Action>) {
        // ---- Inline editing inside the board window (same as the editor window)
        if self.inline_edit == Some(m.id) {
            let mut mm = m.clone();
            let paper = self.paper_of(&mm);
            let mut out = EditOut::default();
            let r = ui
                .horizontal(|ui| {
                    ui.add_space(row.depth as f32 * 12.0);
                    egui::Frame::new()
                        .fill(paper)
                        .stroke(Stroke::new(1.5, Color32::from_rgb(60, 110, 220)))
                        .corner_radius(4)
                        .inner_margin(4)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical(|ui| {
                                out = self.edit_surface(ui, &mut mm, paper, true);
                            });
                        });
                })
                .response;
            self.inline_rect = Some(r.rect);
            if self.inline_scroll > 0 {
                self.inline_scroll -= 1;
                ui.scroll_to_rect(r.rect, None);
                ui.ctx().request_repaint();
            }
            if out.menu {
                let ctx = ui.ctx().clone();
                self.open_menu(&ctx, MenuKind::Editor(m.id));
            }
            if mm != *m {
                mm.updated = Local::now();
                *self.db.memo_mut(m.id).unwrap() = mm;
                self.touch();
            }
            if out.done {
                self.close_editor(m.id);
            }
            if out.fold {
                self.fold_board(m.project);
            }
            return;
        }
        let fill = self.memo_fill(m);
        let selected = self.selected == Some(m.id);
        // The title bar follows the style of the first body character
        let (fc, fs, _) = m.styles.first().map(|r| (r.c, r.s, r.f)).unwrap_or(m.base_style());
        let bx = m.capture_box;
        let text_color = if bx { capbox::INK } else { c(TEXT_COLORS[(fc as usize).min(TEXT_COLORS.len() - 1)].1) };
        let size = FONT_SIZES[(fs as usize).min(FONT_SIZES.len() - 1)].1;
        let mode = m.mode;
        let mut body_resp: Option<egui::Response> = None;
        let mut body_edit = false;
        let mut todo_toggle: Option<usize> = None;
        // Note with a hidden title bar: only a thin strip on top. Hovering it shows the title bar briefly
        let hide_title = m.hide_title && mode == ViewMode::Full;
        let peek = hide_title && {
            let prev = self.row_prev.get(&m.project).and_then(|v| v.iter().find(|r| r.0 == m.id).map(|r| r.1));
            let pos = ui.ctx().pointer_hover_pos();
            let reach = if self.memo_peek.contains(&m.id) { 28.0 } else { 9.0 };
            match (prev, pos) {
                (Some(r), Some(q)) => q.x >= r.left() && q.x <= r.right() && q.y >= r.top() - 1.0 && q.y <= r.top() + reach,
                _ => false,
            }
        } && self.drag_memo.is_none();
        if peek {
            self.memo_peek.insert(m.id);
        } else {
            self.memo_peek.remove(&m.id);
        }
        let show_header = !hide_title || peek;
        let mut strip_dbl = false;

        let resp = ui
            .scope_builder(UiBuilder::new().id_salt(("row", m.id)).sense(Sense::click_and_drag()), |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(row.depth as f32 * 12.0);
                    // Capture collection: the gradient background is painted here once the size is known
                    let bg = ui.painter().add(egui::Shape::Noop);
                    let fr = egui::Frame::new()
                        .fill(if bx { Color32::TRANSPARENT } else { fill })
                        .stroke(if selected { Stroke::new(2.0, Color32::from_rgb(60, 110, 220)) } else { Stroke::new(0.5, Color32::from_gray(190)) })
                        .corner_radius(4)
                        .inner_margin(egui::Margin::symmetric(4, 2))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            if !m.visible {
                                ui.set_opacity(0.45);
                            }
                            ui.vertical(|ui| {
                            let mut strip_rect: Option<egui::Rect> = None;
                            if !show_header || peek {
                                let (sr, sresp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::click());
                                strip_rect = Some(sr);
                                let dc = if bx { capbox::INK_WEAK } else { darker(fill, 0.6).gamma_multiply(0.7) };
                                for k in -2..=2 {
                                    ui.painter().circle_filled(egui::pos2(sr.center().x + k as f32 * 5.0, sr.center().y), 1.1, dc);
                                }
                                if sresp.double_clicked() {
                                    strip_dbl = true;
                                }
                            }
                            if show_header {
                            let mut draw_hdr = |ui: &mut egui::Ui| {
                            ui.horizontal(|ui| {
                                // Fold/expand triangle: expanded shows the content; hovering while folded previews part of it
                                let open = mode == ViewMode::Full;
                                let (r, tri) = ui.allocate_exact_size(Vec2::new(14.0, 18.0), Sense::click());
                                let hot = tri.hovered();
                                let col = if bx { if hot { Color32::from_rgb(140, 190, 255) } else { capbox::INK_WEAK } } else if hot { Color32::from_rgb(30, 110, 235) } else { Color32::from_gray(95) };
                                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, if open { "▼" } else { "▶" }, FontId::proportional(if hot { 13.0 } else { 12.0 }), col);
                                if tri.clicked() {
                                    actions.push(Action::SetMode(m.id, if open { ViewMode::Line } else { ViewMode::Full }));
                                }
                                if !open && hot {
                                    let maxw = (ui.ctx().content_rect().width() - 20.0).clamp(150.0, 360.0);
                                    let mut pm = m.clone();
                                    let mut short: String = pm.body.lines().take(12).collect::<Vec<_>>().join("\n");
                                    if short.chars().count() > 400 {
                                        short = short.chars().take(400).collect();
                                    }
                                    let cut = short.chars().count() < pm.body.chars().count();
                                    pm.body = short;
                                    tri.on_hover_ui(|ui| {
                                        ui.set_max_width(maxw);
                                        if bx {
                                            // Capture collection: thumbnails of the last few items
                                            ui.horizontal_wrapped(|ui| {
                                                let k = m.attachments.len().saturating_sub(8);
                                                for a in &m.attachments[k..] {
                                                    capbox::tile(ui, a, Sense::hover());
                                                }
                                            });
                                            return;
                                        }
                                        let _ = body_view(ui, &pm, None);
                                        if cut {
                                            ui.label(RichText::new("…").weak());
                                        }
                                    });
                                }
                                // Right end: clip (attachment count), number of folded children
                                let att = !m.attachments.is_empty();
                                let kids = if row.has_children && m.collapsed { self.db.children(m.project, Some(m.id)).len() } else { 0 };
                                let gap = ui.spacing().item_spacing.x;
                                let chev = mode == ViewMode::Full;
                                let reserve = if att { 30.0 + gap } else { 0.0 } + if kids > 0 { 30.0 + gap } else { 0.0 } + if chev { 14.0 + gap } else { 0.0 } + 14.0 + gap + 18.0 + gap + 1.0;
                                let w = (ui.available_width() - reserve).max(20.0);
                                // On hover: last modified time at the right of the title bar (faint, to the minute)
                                let stamp = m.updated.format("%Y-%m-%d %H:%M").to_string();
                                ui.allocate_ui_with_layout(Vec2::new(w, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.set_min_width(w);
                                    let line = egui::Rect::from_min_size(ui.max_rect().min, Vec2::new(w, 20.0));
                                    let show_time = ui.rect_contains_pointer(line);
                                    let stamp_w = if show_time { 92.0 } else { 0.0 };
                                    ui.allocate_ui_with_layout(Vec2::new((w - stamp_w).max(20.0), 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        ui.add(egui::Label::new(RichText::new(Db::short_title(m)).color(text_color).size(size).family(egui::FontFamily::Name("bold".into()))).truncate().selectable(false));
                                    });
                                    if show_time {
                                        let r = ui.max_rect();
                                        ui.painter().text(egui::pos2(r.right() - 2.0, r.center().y), egui::Align2::RIGHT_CENTER, &stamp, FontId::proportional(10.0), if bx { capbox::INK_WEAK } else { Color32::from_gray(90).gamma_multiply(0.6) });
                                    }
                                });
                                if att {
                                    ui.add_sized([30.0, 18.0], egui::Label::new(if bx { RichText::new(format!("📎{}", m.attachments.len())).small().color(capbox::INK_WEAK) } else { RichText::new(format!("📎{}", m.attachments.len())).small().weak() }));
                                }
                                if kids > 0 {
                                    let b = ui.add_sized([30.0, 18.0], egui::Button::new(RichText::new(format!("+{kids}")).small()).frame(false));
                                    if b.on_hover_text(tr("접어 둔 하위 메모 펼치기")).clicked() {
                                        actions.push(Action::ToggleCollapse(m.id));
                                    }
                                }
                                // Small circle = fold into a bottom tag
                                {
                                    let (dr, dresp) = ui.allocate_exact_size(Vec2::new(14.0, 18.0), Sense::click());
                                    let hot = dresp.hovered();
                                    let col = if bx { if hot { Color32::from_rgb(140, 190, 255) } else { capbox::INK_WEAK } } else if hot { Color32::from_rgb(30, 110, 235) } else { Color32::from_gray(120).gamma_multiply(0.7) };
                                    ui.painter().circle_stroke(dr.center(), 3.6, Stroke::new(1.4, col));
                                    if dresp.on_hover_text(tr("바닥 단추로 접기 (더블클릭하면 제자리로)")).clicked() {
                                        actions.push(Action::MemoDock(m.id, true));
                                    }
                                }
                                // Left of ＋: ˄/˅ = hide / always show this note's title bar (expanded notes only)
                                if chev {
                                    let (cr, cresp) = ui.allocate_exact_size(Vec2::new(14.0, 18.0), Sense::click());
                                    let col = if bx { if cresp.hovered() { Color32::from_rgb(140, 190, 255) } else { capbox::INK_WEAK } } else if cresp.hovered() { Color32::from_rgb(30, 110, 235) } else { Color32::from_gray(120).gamma_multiply(0.7) };
                                    let cc = cr.center();
                                    let (a, b) = if m.hide_title { (-2.0, 2.0) } else { (2.0, -2.0) };
                                    ui.painter().line_segment([cc + Vec2::new(-4.0, a), cc + Vec2::new(0.0, b)], Stroke::new(1.4, col));
                                    ui.painter().line_segment([cc + Vec2::new(0.0, b), cc + Vec2::new(4.0, a)], Stroke::new(1.4, col));
                                    if cresp.on_hover_text(if m.hide_title { tr("제목줄 늘 보이기") } else { tr("제목줄 감추기 (맨 위에 마우스를 대면 잠깐 보임)") }).clicked() {
                                        actions.push(Action::MemoToggleTitle(m.id));
                                    }
                                }
                                // Far right: ＋ = add a child note (faint normally, solid on hover)
                                // (not on the capture collection, which only gathers images)
                                let (pr, plus) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), if bx { Sense::hover() } else { Sense::click() });
                                if bx {
                                    return;
                                }
                                let hot = plus.hovered();
                                if hot {
                                    ui.painter().rect_filled(pr.shrink(1.0), 3.0, Color32::from_black_alpha(25));
                                }
                                let pc = if hot { Color32::from_rgb(30, 110, 235) } else { Color32::from_gray(120).gamma_multiply(0.7) };
                                let cc = pr.center();
                                ui.painter().line_segment([cc - Vec2::new(4.5, 0.0), cc + Vec2::new(4.5, 0.0)], Stroke::new(1.6, pc));
                                ui.painter().line_segment([cc - Vec2::new(0.0, 4.5), cc + Vec2::new(0.0, 4.5)], Stroke::new(1.6, pc));
                                if plus.on_hover_text(tr("하위 메모 추가")).clicked() {
                                    actions.push(Action::AddChild(m.id));
                                }
                            });
                            };
                            match strip_rect {
                                // A peeking hidden title bar is overlaid on the body without taking space (so the window does not shake)
                                Some(sr) if peek => {
                                    let rect = egui::Rect::from_min_size(sr.min - Vec2::new(0.0, 1.0), Vec2::new(sr.width(), 24.0));
                                    let layer = egui::LayerId::new(egui::Order::Foreground, Id::new(("memo_peek", m.id)));
                                    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layer_id(layer));
                                    child.set_clip_rect(ui.clip_rect());
                                    child.painter().rect(rect.expand2(Vec2::new(4.0, 1.0)), 4.0, if fill.a() < 255 { Color32::WHITE } else { fill }, Stroke::new(0.5, Color32::from_gray(170)), egui::StrokeKind::Inside);
                                    draw_hdr(&mut child);
                                    // Double click on empty space of the overlaid title bar also shows it permanently again
                                    let dc = ui.ctx().input(|i| i.pointer.button_double_clicked(egui::PointerButton::Primary) && i.pointer.interact_pos().map(|q| rect.contains(q)).unwrap_or(false));
                                    if dc {
                                        strip_dbl = true;
                                    }
                                }
                                _ => draw_hdr(ui),
                            }
                            }
                            if mode == ViewMode::Full {
                                // Body height: drag the bottom border (same blinking line + round handle as board windows)
                                let hid = Id::new(("pin_h", m.id));
                                let ph = ui.data(|d| d.get_temp::<f32>(hid)).unwrap_or(m.pin_height).max(30.0);
                                let box_rect = ui
                                    .scope(|ui| {
                                        let w = ui.available_width();
                                        ui.allocate_ui(Vec2::new(w, ph), |ui| {
                                                ui.set_min_size(Vec2::new(w, ph));
                                                ui.set_max_height(ph);
                                                // Put the last cursor (or saved scroll position) about one third from the top
                                                let view_h = ui.available_height();
                                                let mut sa = egui::ScrollArea::vertical().id_salt(("pinscroll", m.id));
                                                if bx {
                                                    // Stick to the bottom so the newest capture (last) is visible
                                                    sa.stick_to_bottom(true).auto_shrink(false).show(ui, |ui| capture_tiles(ui, m, actions));
                                                    return;
                                                }
                                                let mut applied = None;
                                                if self.anchor_pending.contains(&m.id) {
                                                    if let Some(y) = self.anchor_y.get(&m.id) {
                                                        let off = (y - view_h / 3.0).max(0.0);
                                                        sa = sa.vertical_scroll_offset(off);
                                                        applied = Some(off);
                                                        self.anchor_pending.remove(&m.id);
                                                    } else {
                                                        ui.ctx().request_repaint();
                                                    }
                                                }
                                                let mut galley_top = 0.0f32;
                                                let so = sa.show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    galley_top = ui.min_rect().top();
                                                    let (br, at, tg) = body_view(ui, m, Some(&mut *actions));
                                                    if let (Some(a), Some(g)) = (m.anchor, ui.data(|d| d.get_temp::<std::sync::Arc<egui::Galley>>(Id::new(("bv_galley", m.id))))) {
                                                        let n = m.body.chars().count();
                                                        let y = g.pos_from_cursor(egui::text::CCursor::new((a as usize).min(n))).min.y + (br.rect.top() - galley_top);
                                                        self.anchor_y.insert(m.id, y);
                                                    }
                                                    if let Some(sel) = at {
                                                        self.edit_sel.insert(m.id, sel);
                                                        body_edit = true;
                                                    }
                                                    if let Some(i) = tg {
                                                        todo_toggle = Some(i);
                                                    }
                                                    if let Ok(mut g) = self.sel_last.lock() {
                                                        g.bodies.push((ui.ctx().viewport_id(), br.rect.intersect(ui.clip_rect())));
                                                    }
                                                    body_resp = Some(br);
                                                });
                                                // When the user scrolls, that position becomes the new anchor
                                                let off = so.state.offset().y;
                                                let prev = applied.or_else(|| self.anchor_off.get(&m.id).copied());
                                                // For a few frames after aligning (e.g. clipped at the end) only record the actual position
                                                let settling = match self.anchor_settle.get_mut(&m.id) {
                                                    Some(n) if *n > 0 => {
                                                        *n -= 1;
                                                        true
                                                    }
                                                    _ => false,
                                                };
                                                if applied.is_some() {
                                                    self.anchor_settle.insert(m.id, 4);
                                                }
                                                // Only scrolling that happens while the mouse is over this box counts as the user's
                                                let over = ui.ctx().input(|i| i.pointer.hover_pos()).map(|q| so.inner_rect.contains(q)).unwrap_or(false);
                                                if settling {
                                                    self.anchor_off.insert(m.id, off);
                                                } else if let Some(pv) = prev {
                                                    if over && (off - pv).abs() > 2.0 && !ui.ctx().input(|i| i.pointer.any_down() && i.pointer.is_decidedly_dragging()) {
                                                        if let Some(g) = ui.data(|d| d.get_temp::<std::sync::Arc<egui::Galley>>(Id::new(("bv_galley", m.id)))) {
                                                            let c = g.cursor_from_pos(Vec2::new(0.0, off + so.inner_rect.height() / 3.0)).index.0;
                                                            actions.push(Action::SetAnchor(m.id, c));
                                                        }
                                                    }
                                                }
                                                if !settling && (prev.map(|pv| (off - pv).abs() > 2.0).unwrap_or(true) || applied.is_some()) {
                                                    self.anchor_off.insert(m.id, applied.unwrap_or(off));
                                                }
                                            });
                                    })
                                    .response
                                    .rect;
                                let nh = height_grip(ui, box_rect, Id::new(("pin_grip", m.id)), hid, ph).unwrap_or(ph);
                                actions.push(Action::PinHeight(m.id, nh));
                                if !bx {
                                    attachment_chips(ui, m, actions);
                                }
                            }
                            });
                        });
                    if bx {
                        ui.painter().set(bg, capbox::gradient(fr.response.rect, m.id));
                    }
                });
            })
            .response;

        self.row_rects.push((m.id, resp.rect, row.depth));
        if let Some((rid, t0)) = self.reveal_at {
            if rid == m.id {
                let age = t0.elapsed().as_secs_f32();
                if age < 0.3 {
                    ui.scroll_to_rect(resp.rect, Some(egui::Align::Center));
                }
                if age < 1.6 {
                    let a = 0.5 + 0.5 * (age * 8.0).cos();
                    ui.painter().rect_stroke(resp.rect.expand(1.0), 4.0, Stroke::new(2.0, Color32::from_rgb(40, 120, 230).gamma_multiply(a)), egui::StrokeKind::Outside);
                    ui.ctx().request_repaint();
                } else {
                    self.reveal_at = None;
                }
            }
        }
        if strip_dbl {
            actions.push(Action::MemoToggleTitle(m.id));
        }
        if peek {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
        }
        // Dragging the title bar reorders (press and double click still reach the buttons and row below)
        let hdr_h = if show_header { 22.0f32 } else { 9.0 };
        let hdr = egui::Rect::from_min_size(resp.rect.min, Vec2::new(resp.rect.width(), hdr_h.min(resp.rect.height())));
        let dr = resp.clone();
        if dr.drag_started() && ui.ctx().input(|i| i.pointer.press_origin()).map(|p| hdr.contains(p)).unwrap_or(false) {
            self.drag_memo = Some(m.id);
        }
        if self.drag_memo == Some(m.id) && (dr.dragged() || dr.drag_stopped()) {
            let ctx = ui.ctx().clone();
            let target = ctx.pointer_latest_pos().and_then(|pos| {
                let sub = self.db.subtree(m.id);
                let rows: Vec<(u64, egui::Rect, usize)> = self.row_prev.get(&m.project).cloned().unwrap_or_default().into_iter().filter(|r| !sub.contains(&r.0)).collect();
                let hit = rows.iter().find(|r| pos.y >= r.1.top() - 2.0 && pos.y <= r.1.bottom() + 2.0).or_else(|| if rows.first().map(|r| pos.y < r.1.top()).unwrap_or(false) { rows.first() } else { rows.last() });
                hit.map(|r| {
                    let before = pos.y < r.1.center().y;
                    // Lower half of a note with expanded children = before its first child (exactly as shown)
                    if !before {
                        if let Some(k) = rows.iter().position(|x| x.0 == r.0) {
                            if let Some(nx) = rows.get(k + 1).filter(|nx| nx.2 > r.2) {
                                return (nx.0, nx.1, nx.2, true);
                            }
                        }
                    }
                    (r.0, r.1, r.2, before)
                })
            });
            if dr.dragged() {
                ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                let pt = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("rowdrag_fx")));
                if let Some((_, r, depth, before)) = target {
                    let y = if before { r.top() - 1.5 } else { r.bottom() + 1.5 };
                    let x0 = r.left() + 2.0;
                    let _ = depth;
                    pt.line_segment([egui::pos2(x0, y), egui::pos2(r.right(), y)], Stroke::new(2.5, Color32::from_rgb(40, 110, 230)));
                    pt.circle_filled(egui::pos2(x0, y), 3.5, Color32::from_rgb(40, 110, 230));
                }
                if let Some(pos) = ctx.pointer_latest_pos() {
                    let g = pt.layout_no_wrap(Db::short_title(m), FontId::proportional(13.0), if bx { capbox::INK } else { Color32::from_gray(30) });
                    let gr = egui::Rect::from_min_size(pos + Vec2::new(12.0, 4.0), g.size() + Vec2::new(12.0, 6.0));
                    pt.rect_filled(gr, 4.0, self.memo_fill(m).gamma_multiply(0.92));
                    pt.rect_stroke(gr, 4.0, Stroke::new(1.0, Color32::from_rgb(40, 110, 230)), egui::StrokeKind::Inside);
                    pt.galley(gr.min + Vec2::new(6.0, 3.0), g, Color32::from_gray(30));
                }
            }
            if dr.drag_stopped() {
                self.drag_memo = None;
                if let Some((t, _, _, before)) = target {
                    if t != m.id {
                        actions.push(Action::MoveTo(m.id, t, before));
                    }
                }
            }
        }
        if resp.contains_pointer() {
            self.hover_row = Some(m.id);
        } else if self.hover_row == Some(m.id) {
            self.hover_row = None;
        }
        if resp.clicked() {
            actions.push(Action::Select(m.id));
        }
        // Double click anywhere in the body also edits; right click = note menu
        if let Some(i) = todo_toggle {
            actions.push(Action::ToggleTodo(m.id, i));
        }
        let body_dbl = body_resp.as_ref().map(|r| r.double_clicked()).unwrap_or(false);
        let mut body_sec = body_resp.as_ref().map(|r| r.secondary_clicked()).unwrap_or(false);
        // Right click on the body with text selected: the click was intercepted to keep the selection, so open the menu here
        if let Some(br) = &body_resp {
            if let Ok(mut g) = self.sel_last.lock() {
                if let Some((v, pos)) = g.ctx_click {
                    if v == ui.ctx().viewport_id() && br.rect.intersect(ui.clip_rect()).contains(pos) {
                        g.ctx_click = None;
                        body_sec = true;
                    }
                }
            }
        }
        // Clicking the body edits right there; the title bar needs a double click
        if resp.double_clicked() || body_dbl || body_edit {
            if body_edit {
                actions.push(Action::Select(m.id));
            }
            actions.push(Action::Edit(m.id));
        }
        if body_sec {
            actions.push(Action::Select(m.id));
            let ctx = ui.ctx().clone();
            self.open_menu(&ctx, MenuKind::Memo(m.id));
        }
        if resp.secondary_clicked() {
            actions.push(Action::Select(m.id));
            let ctx = ui.ctx().clone();
            self.open_menu(&ctx, MenuKind::Memo(m.id));
        }
    }

    // ------------------------------------------------------------------
    // Editor window
    // ------------------------------------------------------------------
    /// Editing surface (shared by the editor window and inline editing in the board window)
    /// First line = bold title, below = body. The ☰ (top right) and ↵ (bottom right) buttons appear when the mouse comes near
    fn edit_surface(&mut self, ui: &mut egui::Ui, m: &mut Memo, paper: Color32, inline: bool) -> EditOut {
        let id = m.id;
        let vctx = ui.ctx().clone();
        let char_limit = self.db.settings.char_limit;
        let te_id = Id::new(("body_te", id));
        let title_id = Id::new(("title_te", id));
        let mut out = EditOut::default();
        let base = m.base_style();
        let mut styles = richtext::expand(&m.styles, m.body.chars().count(), base);
        let mut pending = self.pending_style.get(&id).copied();
        let start = ui.cursor().min;

        // Initial focus: the title if empty, otherwise the end of the body
        if self.edit_focus.remove(&id) {
            *self.edit_epoch.entry(id).or_insert(0) += 1;
            // Start of editing: match the input language to the character closest to the cursor and show it in the bubble
            let near: Option<&'static str>;
            if m.title.is_empty() && m.body.is_empty() {
                vctx.memory_mut(|mm| mm.request_focus(title_id));
                near = None;
                self.edit_sel.remove(&id);
            } else {
                let n = m.body.chars().count();
                let mut s = egui::TextEdit::load_state(&vctx, te_id).unwrap_or_default();
                // If a word was picked by double click, keep it selected with the cursor at its end; otherwise go to the very end
                let (range, at) = match self.edit_sel.remove(&id) {
                    Some((a, b)) if a < b && b <= n => (egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(b)), b),
                    Some((a, b)) if a == b && b <= n => (egui::text::CCursorRange::one(egui::text::CCursor::new(a)), a),
                    _ => (egui::text::CCursorRange::one(egui::text::CCursor::new(n)), n),
                };
                s.cursor.set_char_range(Some(range));
                s.store(&vctx, te_id);
                vctx.memory_mut(|mm| mm.request_focus(te_id));
                near = imelang::nearest_script(&m.body, at).or_else(|| imelang::nearest_script(&m.title, m.title.chars().count()));
            }
            if let Some(n) = near {
                ime_set_native(n);
            }
            // Show the actual keyboard state, not the intended one (it does not change unless the layout is of that language)
            self.caps = caps_lock_on();
            let sym = ime_sym_at_start(&vctx, near.unwrap_or(self.ime_sym));
            self.ime_sym = sym;
            self.ime_flash = Some((Instant::now(), sym));
        }
        // Ctrl+S / Ctrl+Enter = save and close
        let focused = vctx.memory(|mm| mm.has_focus(te_id) || mm.has_focus(title_id));
        if focused && vctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Enter)) {
            out.done = true;
            out.fold = true;
        } else if focused && vctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S) || i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter)) {
            out.done = true;
        }
        // Esc = finish typing (if a context menu is open, only the menu closes)
        // (egui drops the text box focus as soon as Esc arrives, so test whether this window is in front instead)
        if vctx.input(|i| i.viewport().focused) != Some(false) && !vctx.any_popup_open() && vctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            out.done = true;
        }
        // Pass copy/cut/paste/select all from the context menu to the text box as if typed
        let mine: Vec<egui::Event> = self.inject.iter().filter(|(x, _)| *x == id).map(|(_, e)| e.clone()).collect();
        if !mine.is_empty() && vctx.memory(|mm| mm.has_focus(te_id)) {
            self.inject.retain(|(x, _)| *x != id);
            vctx.input_mut(|i| i.events.extend(mine));
        }
        // In right-to-left text such as Arabic, swap ← and → so the cursor moves in the visible direction
        for (tid, text) in [(te_id, m.body.as_str()), (title_id, m.title.as_str())] {
            if !vctx.memory(|mm| mm.has_focus(tid)) {
                continue;
            }
            let at = egui::TextEdit::load_state(&vctx, tid).and_then(|s| s.cursor.char_range()).map(|r| r.primary.index.0).unwrap_or(0);
            if imelang::rtl_at(text, at) {
                vctx.input_mut(|i| {
                    for e in i.events.iter_mut() {
                        if let egui::Event::Key { key, .. } = e {
                            *key = match *key {
                                egui::Key::ArrowLeft => egui::Key::ArrowRight,
                                egui::Key::ArrowRight => egui::Key::ArrowLeft,
                                k => k,
                            };
                        }
                    }
                });
            }
        }
        // Blinking cursor. Black for English input, blue for other languages such as Korean
        if focused {
            let sym = ime_sym_now(&vctx, self.ime_sym);
            let caps = caps_lock_on();
            if sym != self.ime_sym || (caps != self.caps && imelang::cased(sym)) {
                self.ime_flash = Some((Instant::now(), sym));
                self.ime_sym = sym;
            }
            self.caps = caps;
            vctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        // Blinking cursor. Black for English input, bright blue for other languages such as Korean
        let native = self.ime_sym != "A";
        // CapsLock (scripts with letter case) = slightly thicker cursor, gray for English
        let caps_on = self.caps && imelang::cased(self.ime_sym);
        let cur_col = if native { Color32::from_rgb(40, 140, 255) } else if caps_on { Color32::from_gray(135) } else { Color32::from_gray(20) };
        // Bubble: uppercase with CapsLock ("A", "Я", "DE"), otherwise lowercase ("a", "я", "de")
        let flash = self.ime_flash.filter(|(t, _)| t.elapsed().as_secs_f32() < 0.5);
        let flash = flash.map(|(t, s)| (t, imelang::label(s, self.caps)));
        if let Some((_, s)) = &flash {
            crate::fonts::ensure_text(&vctx, std::iter::once(s.as_str()));
        }
        if flash.is_none() {
            self.ime_flash = None;
        }
        {
            let tc = &mut ui.visuals_mut().text_cursor;
            tc.stroke = Stroke::new(if caps_on { 3.6 } else { 2.0 }, cur_col);
            tc.blink = true;
            tc.on_duration = 0.53;
            tc.off_duration = 0.53;
        }

        // ---- Title: slightly lighter background, bold text
        let title_fill = lerp_col(paper, Color32::WHITE, 0.55);
        egui::Frame::new()
            .fill(title_fill)
            .corner_radius(3)
            .inner_margin(egui::Margin { left: 6, right: 30, top: 3, bottom: 3 })
            .show(ui, |ui| {
                let rtl = imelang::starts_rtl(&m.title);
                let to = (
                    egui::TextEdit::singleline(&mut m.title)
                        .horizontal_align(if rtl { egui::Align::Max } else { egui::Align::Min })
                        .id(title_id)
                        .font(FontId::new(16.0, egui::FontFamily::Name("bold".into())))
                        .text_color(Color32::from_gray(25))
                        .frame(egui::Frame::NONE)
                        .background_color(title_fill)
                        .hint_text(tr("제목"))
                        .desired_width(ui.available_width())
                )
                    .show(ui);
                if let Some(f) = &flash {
                    ime_bubble(ui, &to, f, cur_col);
                }
                let r = to.response.response;
                if r.lost_focus() && vctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                    // Enter in the title → go to the body (the Enter is removed so it does not become a newline there)
                    vctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key { key: egui::Key::Enter, .. })));
                    vctx.memory_mut(|mm| mm.request_focus(te_id));
                }
            });
        ui.add_space(2.0);

        // ---- Body
        {
            {
                    // An image dragged within the body: move the text (![imgN] ) together with its styles
                    let mv_id = Id::new(("img_move", id));
                    if let Some((a, b, to)) = vctx.data_mut(|d| d.remove_temp::<(usize, usize, usize)>(mv_id)) {
                        let mut chars: Vec<char> = m.body.chars().collect();
                        if b <= chars.len() && a < b && (to < a || to > b) && to <= chars.len() {
                            // Including one trailing space
                            let b2 = if chars.get(b) == Some(&' ') { b + 1 } else { b };
                            if to < a || to > b2 {
                                let piece: Vec<char> = chars.drain(a..b2).collect();
                                let pst: Vec<St> = styles.drain(a..b2.min(styles.len())).collect();
                                let at = if to > b2 { to - (b2 - a) } else { to };
                                let mut ins = piece.clone();
                                let mut ist = pst.clone();
                                if b2 == b {
                                    ins.push(' ');
                                    ist.push(ist.last().copied().unwrap_or(base));
                                }
                                // Do not stick to the previous character
                                if at > 0 && !chars[at - 1].is_whitespace() {
                                    ins.insert(0, ' ');
                                    ist.insert(0, ist.first().copied().unwrap_or(base));
                                }
                                let n = ins.len();
                                chars.splice(at..at, ins);
                                let at_s = at.min(styles.len());
                                styles.splice(at_s..at_s, ist);
                                m.body = chars.into_iter().collect();
                                if let Some(mut st) = egui::TextEdit::load_state(&vctx, te_id) {
                                    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(at + n))));
                                    st.store(&vctx, te_id);
                                }
                                vctx.memory_mut(|mm| mm.request_focus(te_id));
                            }
                        }
                    }
                    let before_all = m.body.clone();
                    // Tab / Shift+Tab: inside a list, handle it before the text box does
                    if vctx.memory(|mm| mm.has_focus(te_id)) {
                        if let Some(mut st) = egui::TextEdit::load_state(&vctx, te_id) {
                            let range = st.cursor.char_range();
                            let cur = range.map(|r| r.primary.index.0).unwrap_or(0);
                            let no_sel = range.map(|r| r.primary.index == r.secondary.index).unwrap_or(true);
                            // Backspace at the start of a continuation line / Delete at a line end: remove newline and indentation at once
                            if no_sel {
                                // A key can arrive several times in one frame: count them, handle them and put the rest back
                                let nbs = vctx.input_mut(|i| i.count_and_consume_key(egui::Modifiers::NONE, egui::Key::Backspace));
                                let ndel = if nbs == 0 { vctx.input_mut(|i| i.count_and_consume_key(egui::Modifiers::NONE, egui::Key::Delete)) } else { 0 };
                                let (key, n) = if nbs > 0 { (egui::Key::Backspace, nbs) } else { (egui::Key::Delete, ndel) };
                                if n > 0 {
                                    let r = if key == egui::Key::Backspace { listedit::backspace(&m.body, cur) } else { listedit::delete_forward(&m.body, cur) };
                                    let rest = if let Some((t, c)) = r {
                                        m.body = t;
                                        st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
                                        st.clone().store(&vctx, te_id);
                                        n - 1
                                    } else {
                                        n
                                    };
                                    vctx.input_mut(|i| {
                                        for _ in 0..rest {
                                            i.events.push(egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
                                        }
                                    });
                                }
                            }
                            if listedit::in_list(&m.body, cur) {
                                let key = vctx.input_mut(|i| {
                                    if i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab) {
                                        Some(ListKey::ShiftTab)
                                    } else if i.consume_key(egui::Modifiers::NONE, egui::Key::Tab) {
                                        Some(ListKey::Tab)
                                    } else {
                                        None
                                    }
                                });
                                if let Some((t, c)) = key.and_then(|k| listedit::apply(&m.body, cur, k)) {
                                    m.body = t;
                                    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
                                    st.store(&vctx, te_id);
                                }
                            }
                            // Ctrl+B bold, Ctrl+I italic (selected characters, or the ones typed next if nothing is selected)
                            let flag = vctx.input_mut(|i| {
                                if i.consume_key(egui::Modifiers::COMMAND, egui::Key::B) {
                                    Some(richtext::BOLD)
                                } else if i.consume_key(egui::Modifiers::COMMAND, egui::Key::I) {
                                    Some(richtext::ITALIC)
                                } else {
                                    None
                                }
                            });
                            if let (Some(fl), Some(r)) = (flag, range) {
                                let (a, b) = (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0));
                                toggle_flag(&mut styles, &mut pending, a, b, fl, base);
                            }
                        }
                    }
                    // Home: on a list line go to the first character, not before the bullet (corrected after the text box moved)
                    let home = vctx.memory(|mm| mm.has_focus(te_id)) && vctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::Home, pressed: true, modifiers, .. } if !modifiers.command)));
                    let (enter, shift) = vctx.input(|i| {
                        // Use the Shift state of the event itself (accurate even if the key is released quickly)
                        let ev = i.events.iter().find_map(|e| match e {
                            egui::Event::Key { key: egui::Key::Enter, pressed: true, modifiers, .. } => Some(modifiers.shift),
                            _ => None,
                        });
                        (ev.is_some(), ev.unwrap_or(false))
                    });
                    let labels: Vec<(String, bool)> = m.attachments.iter().map(|a| (a.label.clone(), is_image_path(&a.path))).collect();
                    let st_for_layout = styles.clone();
                    let topt = text_opt(&vctx, m);
                    // Pasted text: "- " "* " at a line start → bullet, "✓ " → checked to-do
                    if vctx.memory(|mm| mm.has_focus(te_id)) {
                        vctx.input_mut(|i| {
                            for e in i.events.iter_mut() {
                                if let egui::Event::Paste(t) = e {
                                    *t = listedit::from_plain(t);
                                }
                            }
                        });
                    }
                    // Pasted image: save as a file, attach it and insert @imgN at the cursor (shown as a small image)
                    let pasted: Vec<std::sync::Arc<egui::ColorImage>> = if vctx.memory(|mm| mm.has_focus(te_id)) {
                        vctx.input_mut(|i| {
                            let v = i.events.iter().filter_map(|e| if let egui::Event::PasteImage(img) = e { Some(img.clone()) } else { None }).collect();
                            i.events.retain(|e| !matches!(e, egui::Event::PasteImage(_)));
                            v
                        })
                    } else {
                        vec![]
                    };
                    for img in pasted {
                        match attach_image(m, &img, "pasted") {
                            Ok(label) => {
                                let mut st = egui::TextEdit::load_state(&vctx, te_id).unwrap_or_default();
                                let n = m.body.chars().count();
                                let (a, b) = st.cursor.char_range().map(|r| {
                                    let (x, y) = (r.primary.index.0, r.secondary.index.0);
                                    (x.min(y).min(n), x.max(y).min(n))
                                }).unwrap_or((n, n));
                                let chars: Vec<char> = m.body.chars().collect();
                                let ins: String = format!("![{label}] ");
                                let mut nb: String = chars[..a].iter().collect();
                                nb.push_str(&ins);
                                nb.extend(chars[b..].iter());
                                if nb.chars().count() <= char_limit {
                                    m.body = nb;
                                    let c = a + ins.chars().count();
                                    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
                                    st.store(&vctx, te_id);
                                }
                            }
                            Err(e) => self.status = trf("그림 붙여넣기 실패: {}", &[&e]),
                        }
                    }
                    // Dropped files/images: link to the original without copying and insert an @fileN / @imgN reference at the cursor
                    let dropped = take_dropped(&vctx);
                    if !dropped.is_empty() {
                        let mut ins = String::new();
                        for path in &dropped {
                            match attach_link(m, path) {
                                Ok(label) => ins.push_str(&format!("@{label} ")),
                                Err(e) => self.status = trf("연결 실패: {}", &[&e]),
                            }
                        }
                        if !ins.is_empty() {
                            let mut st = egui::TextEdit::load_state(&vctx, te_id).unwrap_or_default();
                            let n = m.body.chars().count();
                            let a = st.cursor.char_range().map(|r| r.primary.index.0.min(n)).unwrap_or(n);
                            let chars: Vec<char> = m.body.chars().collect();
                            let mut nb: String = chars[..a].iter().collect();
                            if a > 0 && !chars[a - 1].is_whitespace() {
                                ins.insert(0, ' ');
                            }
                            nb.push_str(&ins);
                            nb.extend(chars[a..].iter());
                            if nb.chars().count() <= char_limit {
                                m.body = nb;
                                st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(a + ins.chars().count()))));
                                st.store(&vctx, te_id);
                            }
                            vctx.memory_mut(|mm| mm.request_focus(te_id));
                            self.status = trf("{}개 연결됨 (원래 파일을 가리킴)", &[&dropped.len()]);
                        }
                    }
                    let before_te = m.body.clone();
                    let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
                        let mut job = styled_job(buf.as_str(), &st_for_layout, base, &labels, topt);
                        job.wrap.max_width = wrap;
                        job.rtl_fill = true;
                        ui.fonts_mut(|f| {
                            hang_indents(&mut job, f);
                            f.layout_job(job)
                        })
                    };
                    let hint = tr("내용…  ( - 로 목록, 우클릭으로 글자색·크기 )");
                    let mut body_clip: Option<egui::Rect> = None;
                    let to = if inline {
                        // Inline editing: keeps the viewed size instead of growing with the text (drag the bottom edge to resize)
                        let epoch = self.edit_epoch.get(&id).copied().unwrap_or(0);
                        let w = ui.available_width();
                        let _ = epoch;
                        // Height: drag the bottom border as in viewing (no hatched handle)
                        let hid = Id::new(("pin_h", id));
                        let ph = ui.data(|d| d.get_temp::<f32>(hid)).unwrap_or(m.pin_height).max(30.0);
                        let boxed = ui.allocate_ui(Vec2::new(w, ph), |ui| {
                            ui.set_min_size(Vec2::new(w, ph));
                            ui.set_max_height(ph);
                            egui::ScrollArea::vertical()
                                .id_salt(("body_inline", id))
                                .show(ui, |ui| {
                                    body_clip = Some(ui.clip_rect());
                                    let avail = ui.available_size();
                                    (
                                        egui::TextEdit::multiline(&mut m.body)
                                            .desired_width(avail.x)
                                            .min_size(avail)
                                            .id(te_id)
                                            .lock_focus(true)
                                            .char_limit(char_limit)
                                            .frame(egui::Frame::NONE)
                                            .background_color(paper)
                                            .hint_text(hint)
                                            .layouter(&mut layouter)
                                    )
                                        .show(ui)
                                })
                                .inner
                        });
                        let to = boxed.inner;
                        if let Some(nh) = height_grip(ui, boxed.response.rect, Id::new(("pin_grip_e", id)), hid, ph) {
                            if (m.pin_height - nh).abs() > 0.5 {
                                m.pin_height = nh;
                            }
                        }
                        to
                    } else {
                        egui::ScrollArea::vertical()
                            .id_salt(("body", id))
                            .show(ui, |ui| {
                                body_clip = Some(ui.clip_rect());
                                let avail = ui.available_size();
                                (
                                    egui::TextEdit::multiline(&mut m.body)
                                        .desired_width(avail.x)
                                        .min_size(avail)
                                        .id(te_id)
                                        .lock_focus(true)
                                        .char_limit(char_limit)
                                        .frame(egui::Frame::NONE)
                                        .background_color(paper)
                                        .hint_text(hint)
                                        .layouter(&mut layouter)
                                )
                                    .show(ui)
                            })
                            .inner
                    };
                    if let Some(f) = &flash {
                        ime_bubble(ui, &to, f, cur_col);
                    }
                    // Checkboxes and images are visible only inside the scroll area
                    let mut clip_ui = ui.new_child(UiBuilder::new());
                    if let Some(c) = body_clip {
                        clip_ui.set_clip_rect(c.intersect(ui.clip_rect()));
                    }
                    if let (Some(i), _) = paint_overlays(&clip_ui, &to.galley, to.galley_pos, &m.body, m, to.response.response.id, None) {
                        // Checkbox pressed: the character count is unchanged, so styles are unaffected
                        if let Some(t) = listedit::toggle_todo_at(&m.body, i) {
                            m.body = t;
                            vctx.memory_mut(|mm| mm.request_focus(te_id));
                        }
                    }
                    let resp = to.response.response.clone();
                    let mut st = egui::TextEdit::load_state(&vctx, te_id);
                    let mut cur = st.as_ref().and_then(|s| s.cursor.char_range()).map(|r| r.primary.index.0).unwrap_or(0);
                    let mut set_cursor = None;
                    if home {
                        if let (Some((ls, cs)), Some(s)) = (listedit::content_start(&m.body, cur), st.as_mut()) {
                            if cur >= ls && cur < cs {
                                if let Some(mut r) = s.cursor.char_range() {
                                    let keep_sel = r.secondary.index != r.primary.index;
                                    r.primary = egui::text::CCursor::new(cs);
                                    if !keep_sel {
                                        r.secondary = r.primary;
                                    }
                                    s.cursor.set_char_range(Some(r));
                                    s.clone().store(&vctx, te_id);
                                    cur = cs;
                                    vctx.request_repaint();
                                }
                            }
                        }
                    }
                    // Enter / Shift+Enter: apply list rules to the newline inserted by the text box (safe with Enter during Korean composition)
                    if enter && m.body.chars().count() > before_te.chars().count() {
                        let chars: Vec<char> = m.body.chars().collect();
                        if cur > 0 && cur <= chars.len() && chars[cur - 1] == '\n' {
                            let mut b = chars.clone();
                            b.remove(cur - 1);
                            let b: String = b.into_iter().collect();
                            let k = if shift && !SHIFT_ENTER_ITEM.load(std::sync::atomic::Ordering::Relaxed) { ListKey::ShiftEnter } else { ListKey::Enter };
                            if let Some((t, c)) = listedit::apply(&b, cur - 1, k) {
                                if t.chars().count() <= char_limit {
                                    m.body = t;
                                    set_cursor = Some(c);
                                }
                            }
                        }
                    }
                    // "- " at a line start → bullet
                    if m.body != before_te {
                        let c0 = set_cursor.unwrap_or(cur);
                        let pre = before_te.chars().zip(m.body.chars()).take_while(|(x, y)| x == y).count();
                        if let Some((t, c)) = listedit::auto_bullet_from(&m.body, pre.min(c0.saturating_sub(1)), c0) {
                            m.body = t;
                            set_cursor = Some(c);
                        }
                    }
                    if let (Some(c), Some(s)) = (set_cursor, st.as_mut()) {
                        s.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
                        s.clone().store(&vctx, te_id);
                        cur = c;
                    }
                    if vctx.memory(|mm| mm.has_focus(te_id)) {
                        self.last_cursor.insert(id, cur);
                    }
                    // The text changed after the text box was drawn, so repaint at once (so a new Shift+Enter line shows immediately)
                    if set_cursor.is_some() {
                        vctx.request_repaint();
                    }
                    // Style sync: new characters use the preset style → otherwise the style of the previous (or next) character
                    if m.body != before_all {
                        let a: Vec<char> = before_all.chars().collect();
                        let b: Vec<char> = m.body.chars().collect();
                        let pre = a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count();
                        let use_pending = pending.filter(|(_, anchor)| *anchor == pre).map(|(s, _)| s);
                        let (at, added) = richtext::sync(&before_all, &m.body, &mut styles, use_pending, base);
                        pending = match use_pending {
                            Some(s) if added > 0 => Some((s, at + added)),
                            _ => None,
                        };
                    } else if let Some((_, anchor)) = pending {
                        if anchor != cur {
                            pending = None;
                        }
                    }
                    // Right click: text color and size (the selection, or the characters typed next)
                    let sel_now = st.as_ref().and_then(|s| s.cursor.char_range()).map(|r| {
                        let (a, b) = (r.primary.index.0, r.secondary.index.0);
                        (a.min(b), a.max(b))
                    });
                    // The text box clears the selection on right click, so remember the previous selection and use it
                    if vctx.input(|i| i.pointer.secondary_pressed()) && resp.hovered() {
                        let prev = self.last_sel.get(&id).copied();
                        self.menu_sel.insert(id, prev.or(sel_now).unwrap_or((cur, cur)));
                        if let (Some((a, b)), Some(s)) = (prev, st.as_mut()) {
                            {
                                s.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(b))));
                                s.clone().store(&vctx, te_id);
                            }
                        }
                    } else if !resp.context_menu_opened() {
                        if let Some(sv) = sel_now {
                            self.last_sel.insert(id, sv);
                        }
                    }
                    let sel = self.menu_sel.get(&id).copied().or(sel_now);
                    let mut refocus: Option<(usize, usize)> = None;
                    let mut edit_op: Option<EditOp> = None;
                    let mut edit_at = (0usize, 0usize);
                    resp.context_menu(|ui| {
                        let (a, b) = sel.unwrap_or((cur, cur));
                        let now = if a < b { styles.get(a).copied().unwrap_or(base) } else { pending.map(|p| p.0).or_else(|| if a > 0 { styles.get(a - 1).copied() } else { styles.first().copied() }).unwrap_or(base) };
                        // Editing actions: handled directly instead of faking keys (works regardless of window focus)
                        ui.add_enabled_ui(a < b, |ui| {
                            if ui.add(egui::Button::new(tr("잘라내기")).shortcut_text("Ctrl+X")).clicked() {
                                edit_op = Some(EditOp::Cut);
                            }
                            if ui.add(egui::Button::new(tr("복사")).shortcut_text("Ctrl+C")).clicked() {
                                edit_op = Some(EditOp::Copy);
                            }
                        });
                        if ui.add(egui::Button::new(tr("붙여넣기")).shortcut_text("Ctrl+V")).clicked() {
                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                match cb.get_text() {
                                    Ok(t) if !t.is_empty() => edit_op = Some(EditOp::Paste(t)),
                                    _ => {
                                        if let Ok(img) = cb.get_image() {
                                            let ci = egui::ColorImage::from_rgba_unmultiplied([img.width, img.height], &img.bytes);
                                            self.inject.push((id, egui::Event::PasteImage(std::sync::Arc::new(ci))));
                                        }
                                    }
                                }
                            }
                            if edit_op.is_none() {
                                refocus = Some((a, b));
                            }
                        }
                        if ui.add(egui::Button::new(tr("모두 선택")).shortcut_text("Ctrl+A")).clicked() {
                            edit_op = Some(EditOp::SelectAll);
                        }
                        if edit_op.is_some() || refocus.is_some() {
                            edit_at = (a, b);
                            ui.close();
                            return;
                        }
                        ui.separator();
                        ui.label(RichText::new(if a < b { tr("선택한 글자") } else { tr("이제부터 칠 글자") }).small().weak());
                        let mut pick: Option<St> = None;
                        let mut flag: Option<u8> = None;
                        ui.horizontal(|ui| {
                            let on_b = now.2 & richtext::BOLD != 0;
                            let on_i = now.2 & richtext::ITALIC != 0;
                            // B in the bold font, i in the italic font
                            crate::fonts::ensure(ui.ctx(), 1);
                            crate::fonts::ensure(ui.ctx(), 5);
                            let bf = FontId::new(16.0, crate::fonts::family(1, true));
                            if ui.add(egui::Button::new(RichText::new("B").font(bf)).selected(on_b).min_size(Vec2::new(28.0, 24.0))).on_hover_text(tr("굵게 (Ctrl+B)")).clicked() {
                                flag = Some(richtext::BOLD);
                            }
                            let ifnt = FontId::new(17.0, crate::fonts::family(5, false));
                            if ui.add(egui::Button::new(RichText::new("i").font(ifnt).italics()).selected(on_i).min_size(Vec2::new(28.0, 24.0))).on_hover_text(tr("기울임 (Ctrl+I)")).clicked() {
                                flag = Some(richtext::ITALIC);
                            }
                        });
                        if let Some(fl) = flag {
                            toggle_flag(&mut styles, &mut pending, a, b, fl, base);
                            refocus = Some((a, b));
                            ui.close();
                        }
                        ui.horizontal(|ui| {
                            for (i, (name, rgb)) in TEXT_COLORS.iter().enumerate() {
                                // A hand-drawn circle instead of a symbol the font lacks (◉). The current color has an outer ring
                                let (r, resp) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
                                let col = c(*rgb);
                                ui.painter().circle_filled(r.center(), if resp.hovered() { 8.0 } else { 7.0 }, col);
                                if now.0 as usize == i {
                                    ui.painter().circle_stroke(r.center(), 10.0, Stroke::new(1.6, col));
                                }
                                if resp.on_hover_text(tr(name)).clicked() {
                                    pick = Some((i as u8, now.1, now.2));
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            for (i, (name, sz)) in FONT_SIZES.iter().enumerate() {
                                if ui.add(egui::Button::new(RichText::new(crate::i18n::sample()).size(*sz)).selected(now.1 as usize == i)).on_hover_text(tr(name)).clicked() {
                                    pick = Some((now.0, i as u8, now.2));
                                }
                            }
                        });
                        if ui.button(tr("기본 글자로")).clicked() {
                            pick = Some(base);
                        }
                        if let Some(p) = pick {
                            if a < b {
                                for s in styles.iter_mut().take(b).skip(a) {
                                    *s = p;
                                }
                            } else {
                                pending = Some((p, a));
                            }
                            refocus = Some((a, b));
                            ui.close();
                        }
                    });
                    if let Some(op) = edit_op {
                        let n = m.body.chars().count();
                        let (a, b) = (edit_at.0.min(n), edit_at.1.min(n));
                        let chars: Vec<char> = m.body.chars().collect();
                        let picked: String = chars[a..b].iter().collect();
                        match op {
                            // Copy/cut: restore the selection and send the text box the same event as Ctrl+C / Ctrl+X
                            // (the path that works from the keyboard) + also write the clipboard directly
                            EditOp::Copy => {
                                self.put_clipboard(&picked, Some(id));
                                self.inject.push((id, egui::Event::Copy));
                                refocus = Some((a, b));
                            }
                            EditOp::Cut => {
                                self.put_clipboard(&picked, Some(id));
                                self.inject.push((id, egui::Event::Cut));
                                refocus = Some((a, b));
                            }
                            EditOp::Paste(t) => {
                                let t = listedit::from_plain(&t.replace("\r\n", "\n"));
                                let room = char_limit.saturating_sub(n - (b - a));
                                let t: String = t.chars().take(room).collect();
                                let k = t.chars().count();
                                let st_new = if a > 0 { styles.get(a - 1).copied().unwrap_or(base) } else { styles.first().copied().unwrap_or(base) };
                                let mut nb: String = chars[..a].iter().collect();
                                nb.push_str(&t);
                                nb.extend(chars[b..].iter());
                                m.body = nb;
                                let (sa, sb) = (a.min(styles.len()), b.min(styles.len()));
                                styles.splice(sa..sb, std::iter::repeat(st_new).take(k));
                                refocus = Some((a + k, a + k));
                            }
                            EditOp::SelectAll => refocus = Some((0, n)),
                        }
                    }
                    // Return focus and cursor to the text box so typing can continue right after using the menu
                    if let Some((a, b)) = refocus {
                        let mut s = egui::TextEdit::load_state(&vctx, te_id).unwrap_or_default();
                        s.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(b))));
                        s.store(&vctx, te_id);
                        vctx.memory_mut(|mm| mm.request_focus(te_id));
                        vctx.request_repaint();
                    }
                    if !resp.context_menu_opened() && !vctx.input(|i| i.pointer.secondary_pressed() || i.pointer.secondary_down()) {
                        self.menu_sel.remove(&id);
                    }
            }
        }
        m.styles = richtext::compress(&styles, base);
        match pending {
            Some(p) => {
                self.pending_style.insert(id, p);
            }
            None => {
                self.pending_style.remove(&id);
            }
        }

        // ---- Corner buttons (appear translucent when the mouse comes near)
        let rect = egui::Rect::from_min_max(start, egui::pos2(ui.max_rect().right(), ui.min_rect().bottom().max(start.y + 60.0)));
        let hover = vctx.pointer_hover_pos().filter(|p| rect.expand(6.0).contains(*p));
        let near = |c: egui::Pos2, w: f32, h: f32| hover.map(|p| (p.x - c.x).abs() < w && (p.y - c.y).abs() < h).unwrap_or(false);
        let ink = darker(paper, 0.35);
        let menu_open = matches!(self.menu.as_ref().map(|pm| pm.kind), Some(MenuKind::Editor(x)) if x == id);
        let mr = egui::Rect::from_center_size(egui::pos2(rect.right() - 13.0, rect.top() + 13.0), Vec2::splat(22.0));
        if near(mr.center(), 44.0, 30.0) || menu_open {
            let r = ui.interact(mr, Id::new(("emenu", id)), Sense::click());
            let a = if r.hovered() || menu_open { 0.95 } else { 0.45 };
            let p = ui.painter();
            p.rect_filled(mr, 5.0, lerp_col(paper, Color32::WHITE, 0.6).gamma_multiply(a));
            for k in [-5.0, 0.0, 5.0] {
                let y = mr.center().y + k;
                p.line_segment([egui::pos2(mr.left() + 5.0, y), egui::pos2(mr.right() - 5.0, y)], Stroke::new(1.6, ink.gamma_multiply(a)));
            }
            if r.on_hover_text(tr("메뉴")).clicked() {
                out.menu = true;
            }
        }
        let inset = if inline { 13.0 } else { 20.0 };
        let dr = egui::Rect::from_center_size(egui::pos2(rect.right() - inset, rect.bottom() - inset), Vec2::splat(24.0));
        if near(dr.center(), 44.0, 34.0) {
            let r = ui.interact(dr, Id::new(("edone", id)), Sense::click());
            let a = if r.hovered() { 0.95 } else { 0.45 };
            let p = ui.painter();
            p.circle_filled(dr.center(), 12.0, lerp_col(paper, Color32::WHITE, 0.6).gamma_multiply(a));
            p.circle_stroke(dr.center(), 12.0, Stroke::new(1.0, ink.gamma_multiply(a * 0.6)));
            // ↵ shape
            let c0 = dr.center();
            let s = Stroke::new(1.8, ink.gamma_multiply(a));
            let top = egui::pos2(c0.x + 5.0, c0.y - 6.0);
            let corner = egui::pos2(c0.x + 5.0, c0.y + 3.0);
            let tip = egui::pos2(c0.x - 6.0, c0.y + 3.0);
            p.line_segment([top, corner], s);
            p.line_segment([corner, tip], s);
            p.line_segment([tip, egui::pos2(tip.x + 4.0, tip.y - 4.0)], s);
            p.line_segment([tip, egui::pos2(tip.x + 4.0, tip.y + 4.0)], s);
            if r.on_hover_text(tr("등록하고 닫기 (Ctrl+S, Ctrl+Enter)")).clicked() {
                out.done = true;
            }
        }
        out
    }

    fn editors(&mut self, ctx: &egui::Context) {
        let vis_cmd = self.vis_cmd;
        let ids = self.editors.clone();
        for id in ids {
            let Some(orig) = self.db.memo(id).cloned() else {
                self.editors.retain(|e| *e != id);
                continue;
            };
            if orig.trashed.is_some() {
                self.close_editor(id);
                continue;
            }
            let mut m = orig.clone();
            let mut open = true;
            let mut fold = false;
            let mut add_file: Option<std::path::PathBuf> = None;
            let paper = self.paper_of(&m);
            let edge = darker(paper, 0.7);
            let near = self
                .db
                .project(orig.project)
                .map(|p| {
                    let pos = p.pos.unwrap_or([100.0, 100.0]);
                    let size = p.size.unwrap_or([300.0, 380.0]);
                    [pos[0] + size[0] + 8.0, pos[1]]
                })
                .unwrap_or([200.0, 100.0]);
            let builder = egui::ViewportBuilder::default()
                .with_title(format!("{} - matdol memo", Db::short_title(&m)))
                .with_decorations(false)
                .with_taskbar(false)
                .with_resizable(true)
                .with_position(*self.editor_pos.entry(id).or_insert(near))
                .with_inner_size(*self.open_sizes.entry(format!("editor:{id}")).or_insert_with(|| crate::chrome::first_size(ctx, &self.db.settings.win_sizes, "editor", [420.0, 440.0])))
                .with_min_inner_size([220.0, 140.0])
                .with_window_level(egui::WindowLevel::AlwaysOnTop)
                .with_icon(crate::tray::app_icon_data());
            ctx.show_viewport_immediate(egui::ViewportId::from_hash_of(("editor", id)), builder, |ui, _class| {
                let vctx = ui.ctx().clone();
                if let Some(v) = vis_cmd {
                    vctx.send_viewport_cmd(egui::ViewportCommand::Visible(v));
                }
                if vctx.input(|i| i.viewport().close_requested()) {
                    open = false;
                }
                if vctx.input(|i| i.viewport().focused) == Some(true) {
                    self.frame_focus = true;
                }
                // Borderless window: drag the empty margin to move it
                let full = vctx.content_rect();
                let bg = ui.interact(full, Id::new(("edrag", id)), Sense::click_and_drag());
                if bg.drag_started() {
                    vctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                let mut menu = false;
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(paper).stroke(Stroke::new(1.0, edge)).inner_margin(6))
                    .show(ui, |ui| {
                        let o = self.edit_surface(ui, &mut m, paper, false);
                        if o.done {
                            open = false;
                        }
                        if o.fold {
                            fold = true;
                        }
                        menu = o.menu;
                    });
                if menu {
                    self.open_menu(&vctx, MenuKind::Editor(id));
                }
                // Resizing: same look as board windows (four edges and corners)
                crate::chrome::edge_resize(ui, Id::new(("editor", id)), 30.0, true);
                if crate::chrome::track_size(&vctx, &mut self.db.settings.win_sizes, "editor") {
                    self.touch();
                }
            });
            if let Some(path) = add_file {
                match attach_file(&mut m, &path) {
                    Ok(label) => self.status = trf("@{} 첨부됨", &[&label]),
                    Err(e) => self.status = trf("첨부 실패: {}", &[&e]),
                }
            }
            if m != orig {
                m.updated = Local::now();
                *self.db.memo_mut(id).unwrap() = m;
                self.touch();
            }
            if !open {
                self.close_editor(id);
            }
            if fold {
                self.fold_board(orig.project);
            }
        }
    }

    /// Move or copy to another board: pick a board, then [Move] or [Copy]
    fn transfer_window(&mut self, ctx: &egui::Context) {
        const TRANSFER_W: f32 = 310.0;
        let Some(m) = self.transfer.as_ref().and_then(|d| self.db.memo(d.memo)).cloned() else {
            self.transfer = None;
            return;
        };
        let boards: Vec<(u64, String)> = self.db.projects.iter().filter(|p| p.id != m.project && p.trashed.is_none()).map(|p| (p.id, p.name.clone())).collect();
        let has_children = !self.db.children(m.project, Some(m.id)).is_empty();
        let name = if m.title.trim().is_empty() { m.body.lines().next().unwrap_or("").chars().take(24).collect::<String>() } else { m.title.chars().take(24).collect() };
        let title = tr("다른 메모판으로 옮기기·복사").to_string();
        let size = self.fitted("transfer", [TRANSFER_W, 128.0 + boards.len().clamp(1, 8) as f32 * 24.0]);
        let pos = self.dialog_pos(ctx, "transferpos", size);
        let b = egui::ViewportBuilder::default()
            .with_title(title.clone())
            .with_decorations(false)
            .with_taskbar(false)
            .with_resizable(false)
            .with_position(pos)
            .with_inner_size(size)
            .with_window_level(egui::WindowLevel::AlwaysOnTop);
        let (mut close, mut do_move, mut do_copy) = (false, false, false);
        let mut want = size;
        let Some(dlg) = &mut self.transfer else { return };
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("transfer"), b, |ui, _| {
            let vctx = ui.ctx().clone();
            if vctx.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
            let wbg = ui.visuals().window_fill;
            if crate::chrome::title_bar(ui, Id::new("transfer"), &title, darker(wbg, 0.94), Color32::from_gray(40)) {
                close = true;
            }
            egui::CentralPanel::default().show(ui, |ui| {
                want = crate::chrome::fit_body(ui, TRANSFER_W, crate::chrome::TITLE_H, |ui| {
                ui.label(RichText::new(format!("‘{}’", if name.is_empty() { tr("(빈 메모)").to_string() } else { name.clone() })).strong());
                ui.add_space(4.0);
                if boards.is_empty() {
                    ui.label(RichText::new(tr("다른 메모판이 없습니다.")).weak());
                } else {
                    egui::ScrollArea::vertical().max_height(8.0 * 24.0).show(ui, |ui| {
                        for (id, n) in &boards {
                            ui.radio_value(&mut dlg.target, Some(*id), n.as_str());
                        }
                    });
                }
                ui.add_space(4.0);
                ui.add_enabled_ui(has_children, |ui| ui.checkbox(&mut dlg.with_children, tr("하위 메모도 함께 복사")));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let ok = dlg.target.is_some();
                    if ui.add_enabled(ok && !m.capture_box, egui::Button::new(tr("옮기기"))).on_hover_text(tr("하위 메모도 함께 옮겨집니다")).clicked() {
                        do_move = true;
                    }
                    if ui.add_enabled(ok, egui::Button::new(tr("복사"))).clicked() {
                        do_copy = true;
                    }
                    if ui.button(tr("취소")).clicked() {
                        close = true;
                    }
                });
                });
            });
            let full = ui.ctx().content_rect();
            ui.painter().rect_stroke(full, 0.0, Stroke::new(1.0, Color32::from_gray(160)), egui::StrokeKind::Inside);
        });
        let (memo, target, kids) = (dlg.memo, dlg.target, dlg.with_children);
        self.fit_to(ctx, "transfer", want);
        if let (Some(t), true) = (target, do_move || do_copy) {
            let tname = self.db.project(t).map(|p| p.name.clone()).unwrap_or_default();
            if do_move {
                for id in self.db.subtree(memo) {
                    if self.editors.contains(&id) || self.inline_edit == Some(id) {
                        self.close_editor(id);
                    }
                }
                if self.db.move_to_project(memo, t) {
                    self.status = trf("‘{}’ 메모판으로 옮겼습니다.", &[&tname]);
                    self.selected = Some(memo);
                }
            } else if let Some(nid) = self.db.copy_to_project(memo, t, kids) {
                self.status = trf("‘{}’ 메모판에 복사했습니다.", &[&tname]);
                self.selected = Some(nid);
            }
            // Expand the receiving board if folded, so the note is visible
            if self.db.project(t).map(|p| p.collapsed).unwrap_or(false) {
                if let Some(pr) = self.db.project_mut(t) {
                    pr.collapsed = false;
                    let size = pr.size.unwrap_or([300.0, 380.0]);
                    self.pending_size.push((t, size));
                }
            }
            self.touch();
            close = true;
        }
        if close {
            self.transfer = None;
            self.forget("transferpos", "transfer");
        }
    }

    /// Note settings windows (for both the editor window and inline editing)
    fn settings_windows(&mut self, ctx: &egui::Context) {
        let ids: Vec<u64> = self.memo_settings.iter().copied().collect();
        for id in ids {
            let Some(orig) = self.db.memo(id).cloned() else {
                self.memo_settings.remove(&id);
                continue;
            };
            if orig.trashed.is_some() {
                self.memo_settings.remove(&id);
                continue;
            }
            let mut m = orig.clone();
            let mut add_file = None;
            self.memo_settings_window(ctx, &mut m, &mut add_file);
            if let Some(path) = add_file {
                match attach_file(&mut m, &path) {
                    Ok(label) => self.status = trf("@{} 첨부됨", &[&label]),
                    Err(e) => self.status = trf("첨부 실패: {}", &[&e]),
                }
            }
            if m != orig {
                if m.parent != orig.parent {
                    m.order = self.db.next_order(m.project, m.parent);
                }
                m.updated = Local::now();
                *self.db.memo_mut(id).unwrap() = m;
                self.touch();
            }
            if self.trash_request.remove(&id) {
                self.memo_settings.remove(&id);
                self.apply(vec![Action::Trash(id)]);
            }
        }
    }

    /// Note settings window (rarely used options)
    fn memo_settings_window(&mut self, ctx: &egui::Context, m: &mut Memo, add_file: &mut Option<std::path::PathBuf>) {
        let id = m.id;
        let groups = self.db.project(m.project).map(|p| p.groups.clone()).unwrap_or_default();
        let subtree = self.db.subtree(id);
        let mut parents: Vec<(u64, String)> = self
            .db
            .shown_order(m.project)
            .into_iter()
            .filter_map(|x| self.db.memo(x))
            .filter(|x| !subtree.contains(&x.id))
            .map(|x| (x.id, Db::short_title(x)))
            .collect();
        parents.sort_by(|a, b| a.1.cmp(&b.1));
        let master_all = self.db.settings.lock_all_with_master && self.db.settings.master_pw.is_some();
        let pos = self.editor_pos.get(&id).map(|p| [p[0] + 30.0, p[1] + 40.0]).unwrap_or([240.0, 140.0]);
        let ms_title = trf("메모 설정 - {}", &[&Db::short_title(m)]);
        let mut sizes = std::mem::take(&mut self.db.settings.win_sizes);
        let mut size_changed = false;
        let builder = egui::ViewportBuilder::default()
            .with_title(ms_title.clone())
            .with_decorations(false)
            .with_position(pos)
            .with_inner_size(*self.open_sizes.entry(format!("memoset:{id}")).or_insert_with(|| crate::chrome::first_size(ctx, &sizes, "memoset", [470.0, 356.0])))
            .with_min_inner_size([300.0, 200.0])
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_icon(crate::tray::app_icon_data());
        let date_buf = self.date_bufs.entry(id).or_insert_with(|| m.date.to_string());
        let path_buf = self.path_bufs.entry(id).or_default();
        let pw_buf = self.pw_bufs.entry(id).or_default();
        let mut close = false;
        let mut trash = false;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of(("memoset", id)), builder, |ui, _class| {
            if ui.ctx().input(|i| i.viewport().close_requested()) {
                close = true;
            }
            let wbg = ui.visuals().window_fill;
            if crate::chrome::title_bar(ui, Id::new(("memoset", id)), &ms_title, darker(wbg, 0.94), Color32::from_gray(40)) {
                close = true;
            }
            egui::CentralPanel::default().frame(egui::Frame::central_panel(ui.style()).stroke(Stroke::NONE)).show(ui, |ui| {
                // Scroll if the window was made narrow
                scroll_both(ui, ("ms_scroll", id), |ui| {
                egui::Grid::new(("ms", id)).num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label(tr("배경색"));
                    ui.vertical(|ui| {
                        let cur = m.bg_custom.map(|x| c(x)).unwrap_or_else(|| c(BG_COLORS[m.bg_color.min(BG_COLORS.len() - 1)].1));
                        match swatches(ui, &BG_COLORS, if m.bg_custom.is_some() { None } else { Some(m.bg_color) }, m.bg_custom, cur, true, Id::new(("memopick", id))) {
                            Some(Pick::Preset(i)) => {
                                m.bg_color = i;
                                m.bg_custom = None;
                            }
                            Some(Pick::Custom(rgb)) => m.bg_custom = Some(rgb),
                            None => {}
                        }
                    });
                    ui.end_row();

                    ui.label(tr("그룹"));
                    let gname = m.group.and_then(|g| groups.iter().find(|x| x.id == g)).map(|g| g.name.clone()).unwrap_or(tr("(없음)").into());
                    egui::ComboBox::from_id_salt(("grp", id)).selected_text(fit_name(ui, &gname, 210.0)).show_ui(ui, |ui| {
                        ui.selectable_value(&mut m.group, None, tr("(없음)"));
                        for g in &groups {
                            ui.selectable_value(&mut m.group, Some(g.id), fit_name(ui, &g.name, 210.0));
                        }
                    });
                    ui.end_row();

                    ui.label(tr("보기 모드"));
                    row_wrapped(ui, |ui| {
                        egui::ComboBox::from_id_salt(("mode", id)).selected_text(m.mode.label()).show_ui(ui, |ui| {
                            for v in ViewMode::ALL {
                                ui.selectable_value(&mut m.mode, v, v.label());
                            }
                        });
                        ui.checkbox(&mut m.visible, tr("화면에 보이기"));
                    });
                    ui.end_row();

                    if m.mode == ViewMode::Locked {
                        ui.label(tr("비밀번호"));
                        row_wrapped(ui, |ui| {
                            let buf = &mut *pw_buf;
                            ui.add(egui::TextEdit::singleline(buf).password(true).char_limit(4).desired_width(hint_width(ui, tr("4자 이내"), 60.0)).hint_text(tr("4자 이내")));
                            if ui.button(if m.lock_pw.is_some() { tr("바꾸기") } else { tr("설정") }).clicked() && !buf.is_empty() {
                                m.lock_pw = Some(pw_hash(buf));
                                buf.clear();
                            }
                            if m.lock_pw.is_some() {
                                ui.label(RichText::new(tr("설정됨")).small().color(Color32::from_rgb(20, 130, 60)));
                                if ui.small_button(tr("지우기")).clicked() {
                                    m.lock_pw = None;
                                }
                            } else if master_all {
                                ui.label(RichText::new(tr("만능 비밀번호 적용 중")).small().weak());
                            } else {
                                ui.label(RichText::new(tr("없으면 더블클릭으로 풀림")).small().weak());
                            }
                        });
                        ui.end_row();
                    }

                    ui.label(tr("상위 메모"));
                    let pname = m.parent.and_then(|p| parents.iter().find(|x| x.0 == p)).map(|x| x.1.clone()).unwrap_or(tr("(최상위)").into());
                    egui::ComboBox::from_id_salt(("par", id)).selected_text(fit_name(ui, &pname, 210.0)).width(220.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut m.parent, None, tr("(최상위)"));
                        for (pid, name) in &parents {
                            ui.selectable_value(&mut m.parent, Some(*pid), fit_name(ui, name, 210.0));
                        }
                    });
                    ui.end_row();

                    ui.label(tr("날짜"));
                    row_wrapped(ui, |ui| {
                        ui.add(egui::TextEdit::singleline(date_buf).desired_width(100.0));
                        match NaiveDate::parse_from_str(date_buf.trim(), "%Y-%m-%d") {
                            Ok(d) => m.date = d,
                            Err(_) => {
                                ui.label(RichText::new("YYYY-MM-DD").color(DARK_RED).small());
                            }
                        }
                        ui.label(RichText::new(trf("만든 때 {}", &[&m.created.format("%Y-%m-%d %H:%M")])).small().weak());
                    });
                    ui.end_row();

                    ui.label(tr("파일 경로로 첨부"));
                    row_wrapped(ui, |ui| {
                        ui.add(egui::TextEdit::singleline(path_buf).hint_text(tr("경로 붙여넣기")).desired_width(200.0));
                        if ui.button(tr("추가")).clicked() && !path_buf.trim().is_empty() {
                            *add_file = Some(std::path::PathBuf::from(path_buf.trim().trim_matches('"')));
                            path_buf.clear();
                        }
                    });
                    ui.end_row();
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(tr("🗑 이 메모 휴지통으로")).clicked() {
                        trash = true;
                    }
                    if ui.button(tr("닫기")).clicked() {
                        close = true;
                    }
                });
                });
            });
            let full = ui.ctx().content_rect();
            ui.painter().rect_stroke(full, 0.0, Stroke::new(1.0, Color32::from_gray(160)), egui::StrokeKind::Inside);
            crate::chrome::edge_resize(ui, Id::new(("memoset", id)), crate::chrome::TITLE_H, true);
            size_changed = crate::chrome::track_size(ui.ctx(), &mut sizes, "memoset");
        });
        self.db.settings.win_sizes = sizes;
        if size_changed {
            self.touch();
        }
        if close {
            self.memo_settings.remove(&id);
        }
        if trash {
            self.trash_request.insert(id);
        }
    }

    // ------------------------------------------------------------------
    // Manager window
    // ------------------------------------------------------------------
    fn manage_window(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        // Main manager window (a regular window)
        let vp = egui::ViewportId::from_hash_of("manage");
        let builder = egui::ViewportBuilder::default()
            .with_title(tr("matdol memo 관리"))
            .with_decorations(false)
            .with_inner_size(*self.open_sizes.entry("manage".into()).or_insert_with(|| crate::chrome::first_size(ctx, &self.db.settings.win_sizes, "manage", [900.0, 620.0])))
            .with_min_inner_size([480.0, 300.0])
            .with_icon(crate::tray::app_icon_data());
        if std::mem::take(&mut self.focus_manage) {
            ctx.send_viewport_cmd_to(vp, egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd_to(vp, egui::ViewportCommand::Focus);
        }
        ctx.show_viewport_immediate(vp, builder, |ui, _class| {
            if ui.ctx().input(|i| i.viewport().close_requested()) {
                self.show_manage = false;
            }
            let wbg = ui.visuals().window_fill;
            if crate::chrome::title_bar(ui, Id::new("manage"), &tr("matdol memo 관리"), darker(wbg, 0.94), Color32::from_gray(40)) {
                self.show_manage = false;
            }
            if !self.status.is_empty() {
                egui::Panel::bottom("status").show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&self.status).small());
                        if ui.small_button(tr("닫기")).clicked() {
                            self.status.clear();
                        }
                    });
                });
            }
            egui::CentralPanel::default().show(ui, |ui| {
                self.manage_contents(ui, actions);
            });
            let full = ui.ctx().content_rect();
            ui.painter().rect_stroke(full, 0.0, Stroke::new(1.0, Color32::from_gray(160)), egui::StrokeKind::Inside);
            crate::chrome::edge_resize(ui, Id::new("manage"), crate::chrome::TITLE_H, true);
            if crate::chrome::track_size(ui.ctx(), &mut self.db.settings.win_sizes, "manage") {
                self.touch();
            }
        });
    }

    fn manage_contents(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.manage_tab, ManageTab::Projects, tr("📋 메모판"));
            ui.selectable_value(&mut self.manage_tab, ManageTab::Map, tr("🗺 메모 맵"));
            ui.selectable_value(&mut self.manage_tab, ManageTab::Timeline, tr("📅 타임라인"));
            ui.selectable_value(&mut self.manage_tab, ManageTab::Groups, tr("🎨 그룹"));
            ui.selectable_value(&mut self.manage_tab, ManageTab::Trash, tr("🗑 휴지통"));
            ui.selectable_value(&mut self.manage_tab, ManageTab::Settings, tr("⚙ 설정"));
        });
        ui.separator();
        if matches!(self.manage_tab, ManageTab::Map | ManageTab::Timeline | ManageTab::Groups) {
            let projects = self.sorted_projects();
            if self.manage_project.map(|p| !projects.contains(&p)).unwrap_or(true) {
                self.manage_project = projects.first().copied();
            }
            let cur = self.manage_project.and_then(|p| self.db.project(p)).map(|p| p.name.clone()).unwrap_or(tr("(메모판 없음)").into());
            ui.horizontal(|ui| {
                ui.label(tr("메모판:"));
                egui::ComboBox::from_id_salt("mproj").selected_text(fit_name(ui, &cur, 300.0)).show_ui(ui, |ui| {
                    for pid in &projects {
                        let name = fit_name(ui, &self.db.project(*pid).unwrap().name, 300.0);
                        ui.selectable_value(&mut self.manage_project, Some(*pid), name);
                    }
                });
            });
        }
        match self.manage_tab {
            ManageTab::Trash => self.trash_tab(ui),
            ManageTab::Map => self.map_tab(ui, actions),
            ManageTab::Timeline => self.timeline_tab(ui, actions),
            ManageTab::Groups => tab_scroll(ui, |ui| self.groups_tab(ui)),
            ManageTab::Projects => tab_scroll(ui, |ui| self.projects_tab(ui, actions)),
            ManageTab::Settings => tab_scroll(ui, |ui| self.settings_tab(ui)),
        }
    }

    fn trash_tab(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(tr("지운 메모는 여기에 보관됩니다. ‘완전히 지우기’를 해야 정말 사라집니다.")).weak());
        let tp: Vec<Project> = self.db.projects.iter().filter(|p| p.trashed.is_some()).cloned().collect();
        let mut tm: Vec<Memo> = self.db.memos.iter().filter(|m| m.trashed.is_some()).cloned().collect();
        tm.sort_by_key(|m| std::cmp::Reverse(m.trashed));
        if tp.is_empty() && tm.is_empty() {
            ui.label(tr("휴지통이 비어 있습니다."));
            return;
        }
        if ui.button(tr("휴지통 비우기")).clicked() {
            self.purge_files = true;
            self.confirm = Some(Confirm::EmptyTrash);
        }
        scroll_both(ui, "trash_scroll", |ui| {
            egui::Grid::new("trash").striped(true).num_columns(4).show(ui, |ui| {
                for p in tp {
                    ui.label(fit_name(ui, &format!("📁 {}", p.name), 300.0)).on_hover_text(&p.name);
                    ui.label(tr("메모판 전체"));
                    ui.label(p.trashed.unwrap().format("%Y-%m-%d %H:%M").to_string());
                    ui.horizontal(|ui| {
                        if ui.button(tr("되살리기")).clicked() {
                            self.db.project_mut(p.id).unwrap().trashed = None;
                            self.touch();
                        }
                        if ui.button(tr("완전히 지우기")).clicked() {
                            self.purge_files = true;
                            self.confirm = Some(Confirm::PurgeProject(p.id));
                        }
                    });
                    ui.end_row();
                }
                for m in tm {
                    let pname = self.db.project(m.project).map(|p| p.name.clone()).unwrap_or_default();
                    let n = self.db.subtree(m.id).len() - 1;
                    let extra = if n > 0 { trf(" (+하위 {})", &[&n]) } else { String::new() };
                    let t = Db::short_title(&m);
                    ui.label(format!("{}{extra}", fit_name(ui, &format!("📝 {t}"), 260.0))).on_hover_text(&t);
                    ui.label(fit_name(ui, &pname, 170.0)).on_hover_text(&pname);
                    ui.label(m.trashed.unwrap().format("%Y-%m-%d %H:%M").to_string());
                    ui.horizontal(|ui| {
                        if ui.button(tr("되살리기")).clicked() {
                            self.db.restore_memo(m.id);
                            self.touch();
                        }
                        if ui.button(tr("완전히 지우기")).clicked() {
                            self.purge_files = true;
                            self.confirm = Some(Confirm::PurgeMemo(m.id));
                        }
                    });
                    ui.end_row();
                }
            });
        });
    }

    fn map_tab(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let Some(pid) = self.manage_project else { return };
        let p = self.db.project(pid).unwrap().clone();
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.map_horizontal, true, tr("↔ 가로"));
            ui.selectable_value(&mut self.map_horizontal, false, tr("↕ 세로"));
            ui.label(RichText::new(tr("같은 그룹은 같은 줄에 나란히 · 클릭하면 편집")).small().weak());
        });
        // Depth-first order = flow order
        let order = self.db.shown_order(pid);
        if order.is_empty() {
            ui.label(tr("메모가 없습니다."));
            return;
        }
        // Row (lane) = group
        let mut lanes: Vec<(Option<u64>, String, Color32)> = p
            .groups
            .iter()
            .map(|g| {
                let name = match (g.start, g.end) {
                    (None, None) => g.name.clone(),
                    (a, b) => format!("{}\n{}~{}", g.name, a.map(|d| d.format("%m/%d").to_string()).unwrap_or_default(), b.map(|d| d.format("%m/%d").to_string()).unwrap_or_default()),
                };
                (Some(g.id), name, c(GROUP_COLORS[g.color % GROUP_COLORS.len()].1))
            })
            .collect();
        lanes.push((None, tr("그룹 없음").into(), Color32::from_gray(245)));
        lanes.retain(|l| order.iter().any(|id| self.db.memo(*id).unwrap().group == l.0));
        let lane_of = |g: Option<u64>| lanes.iter().position(|l| l.0 == g).unwrap_or(0);

        let horiz = self.map_horizontal;
        let (nw, nh) = (130.0, 38.0);
        let (gap_main, gap_lane, label_w) = (24.0, 22.0, 90.0);
        let n = order.len() as f32;
        let nl = lanes.len() as f32;
        let size = if horiz {
            Vec2::new(label_w + n * (nw + gap_main) + 20.0, nl * (nh + gap_lane) + 20.0)
        } else {
            Vec2::new(label_w + nl * (nw + gap_lane) + 20.0, 30.0 + n * (nh + gap_main))
        };
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let painter = ui.painter_at(rect);
            let o = rect.min;
            let pos = |idx: usize, lane: usize| -> egui::Rect {
                let (x, y) = if horiz {
                    (label_w + idx as f32 * (nw + gap_main), 10.0 + lane as f32 * (nh + gap_lane))
                } else {
                    (label_w + lane as f32 * (nw + gap_lane), 30.0 + idx as f32 * (nh + gap_main))
                };
                egui::Rect::from_min_size(o + Vec2::new(x, y), Vec2::new(nw, nh))
            };
            // Lane band
            for (li, (_, name, col)) in lanes.iter().enumerate() {
                let band = if horiz {
                    egui::Rect::from_min_size(o + Vec2::new(0.0, 10.0 + li as f32 * (nh + gap_lane) - 6.0), Vec2::new(size.x, nh + 12.0))
                } else {
                    egui::Rect::from_min_size(o + Vec2::new(label_w + li as f32 * (nw + gap_lane) - 6.0, 0.0), Vec2::new(nw + 12.0, size.y))
                };
                painter.rect_filled(band, 4.0, *col);
                let lp = if horiz { band.left_center() + Vec2::new(6.0, 0.0) } else { band.center_top() + Vec2::new(0.0, 12.0) };
                let align = if horiz { egui::Align2::LEFT_CENTER } else { egui::Align2::CENTER_CENTER };
                let room = if horiz { label_w - 14.0 } else { nw };
                let name = name.split('\n').map(|l| fit_text(ui, l, 12.0, room)).collect::<Vec<_>>().join("\n");
                painter.text(lp, align, name, FontId::proportional(12.0), Color32::from_gray(90));
            }
            let rects: HashMap<u64, egui::Rect> = order
                .iter()
                .enumerate()
                .map(|(i, id)| (*id, pos(i, lane_of(self.db.memo(*id).unwrap().group))))
                .collect();
            // Connection lines
            for id in &order {
                let m = self.db.memo(*id).unwrap();
                if let Some(par) = m.parent {
                    if let (Some(a), Some(b)) = (rects.get(&par), rects.get(id)) {
                        let (p0, p3) = if horiz { (a.right_center(), b.left_center()) } else { (a.center_bottom(), b.center_top()) };
                        let d = if horiz { Vec2::new((p3.x - p0.x).abs() * 0.5, 0.0) } else { Vec2::new(0.0, (p3.y - p0.y).abs() * 0.5) };
                        let bez = egui::epaint::CubicBezierShape::from_points_stroke(
                            [p0, p0 + d, p3 - d, p3],
                            false,
                            Color32::TRANSPARENT,
                            Stroke::new(1.5, Color32::from_rgb(120, 120, 160)),
                        );
                        painter.add(bez);
                    }
                }
            }
            // Nodes
            for id in &order {
                let m = self.db.memo(*id).unwrap().clone();
                let r = rects[id];
                let resp = ui.interact(r, Id::new(("mapnode", *id)), Sense::click());
                let fill = if m.bg_color > 0 { self.memo_fill(&m) } else { Color32::WHITE };
                let stroke = if resp.hovered() { Stroke::new(2.0, Color32::from_rgb(60, 110, 220)) } else { Stroke::new(1.0, Color32::from_gray(140)) };
                painter.rect(r, 5.0, fill, stroke, egui::StrokeKind::Inside);
                let mut t = Db::short_title(&m);
                if m.mode == ViewMode::Locked {
                    t = format!("🔒{}", t.chars().next().unwrap_or(' '));
                }
                if !m.attachments.is_empty() {
                    t = format!("📎{t}");
                }
                let t = fit_text(ui, &t, 13.0, nw - 10.0);
                let col = if m.visible { Color32::from_gray(20) } else { Color32::from_gray(150) };
                painter.text(r.center() - Vec2::new(0.0, 6.0), egui::Align2::CENTER_CENTER, t, FontId::proportional(13.0), col);
                painter.text(r.center() + Vec2::new(0.0, 10.0), egui::Align2::CENTER_CENTER, m.date.format("%m/%d").to_string(), FontId::proportional(10.0), Color32::GRAY);
                if resp.clicked() {
                    actions.push(Action::EditPop(*id));
                }
                resp.on_hover_text(if m.visible { tr("클릭: 편집") } else { tr("(화면에서 숨긴 메모) 클릭: 편집") });
            }
        });
    }

    fn timeline_tab(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let Some(pid) = self.manage_project else { return };
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("구획:"));
            ui.selectable_value(&mut self.tl_unit, TlUnit::Day, tr("일"));
            ui.selectable_value(&mut self.tl_unit, TlUnit::Week, tr("주"));
            ui.selectable_value(&mut self.tl_unit, TlUnit::Month, tr("월"));
            ui.selectable_value(&mut self.tl_unit, TlUnit::Custom, tr("사용자 구획"));
            ui.separator();
            if ui.button(tr("⇅ 날짜 순으로 계층 재정렬")).on_hover_text(tr("같은 상위 메모 아래의 메모들을 날짜 순서로 다시 정렬합니다")).clicked() {
                let mut by_parent: HashMap<Option<u64>, Vec<(NaiveDate, chrono::DateTime<Local>, u64)>> = HashMap::new();
                for m in self.db.memos.iter().filter(|m| m.project == pid) {
                    by_parent.entry(m.parent).or_default().push((m.date, m.created, m.id));
                }
                for (_, mut v) in by_parent {
                    v.sort();
                    for (i, (_, _, id)) in v.into_iter().enumerate() {
                        self.db.memo_mut(id).unwrap().order = i as i64 + 1;
                    }
                }
                self.status = tr("날짜 순으로 재정렬했습니다.").into();
                self.touch();
            }
        });
        if self.tl_unit == TlUnit::Custom {
            let mut del = None;
            egui::CollapsingHeader::new(tr("사용자 구획 설정")).default_open(true).show(ui, |ui| {
                let secs = self.db.project(pid).unwrap().sections.clone();
                for (i, s) in secs.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(trf("{} 부터: {}", &[&s.start, &s.name]));
                        if ui.small_button(tr("삭제")).clicked() {
                            del = Some(i);
                        }
                    });
                }
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.new_section.0).desired_width(90.0));
                    ui.add(egui::TextEdit::singleline(&mut self.new_section.1).hint_text(tr("구획 이름 (예: 1차 설계)")).desired_width(hint_width(ui, tr("구획 이름 (예: 1차 설계)"), 160.0)));
                    if ui.button(tr("구획 추가")).clicked() {
                        if let Ok(d) = NaiveDate::parse_from_str(self.new_section.0.trim(), "%Y-%m-%d") {
                            let name = if self.new_section.1.trim().is_empty() { d.to_string() } else { self.new_section.1.trim().to_string() };
                            let p = self.db.project_mut(pid).unwrap();
                            p.sections.push(Section { start: d, name });
                            p.sections.sort_by_key(|s| s.start);
                            self.new_section.1.clear();
                            self.touch();
                        } else {
                            self.status = tr("날짜는 YYYY-MM-DD 형식으로 적어 주세요.").into();
                        }
                    }
                });
            });
            if let Some(i) = del {
                self.db.project_mut(pid).unwrap().sections.remove(i);
                self.touch();
            }
        }
        self.group_schedule(ui, pid);
        ui.separator();
        let mut list: Vec<Memo> = self.db.shown_order(pid).into_iter().filter_map(|id| self.db.memo(id).cloned()).collect();
        list.sort_by_key(|m| (m.date, m.created));
        let sections = self.db.project(pid).unwrap().sections.clone();
        let key = |d: NaiveDate| -> String {
            match self.tl_unit {
                TlUnit::Day => format!("{} ({})", d.format("%Y-%m-%d"), crate::i18n::weekdays()[d.weekday().num_days_from_monday() as usize]),
                TlUnit::Week => {
                    let w = d.iso_week();
                    trf("{}년 {}주차", &[&w.year(), &w.week()])
                }
                TlUnit::Month => trf("{}년 {}월", &[&d.year(), &d.month()]),
                TlUnit::Custom => sections.iter().rev().find(|s| s.start <= d).map(|s| format!("{} ({}~)", s.name, s.start)).unwrap_or(tr("구획 이전").into()),
            }
        };
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let mut last = String::new();
            for m in &list {
                let k = key(m.date);
                if k != last {
                    ui.add_space(6.0);
                    egui::Frame::new().fill(Color32::from_rgb(235, 232, 220)).inner_margin(egui::Margin::symmetric(6, 2)).corner_radius(3).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.strong(&k);
                    });
                    last = k;
                }
                egui::Frame::new().fill(self.memo_fill(m)).inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(if m.capture_box { RichText::new(m.date.format("%m/%d").to_string()).color(capbox::INK_WEAK) } else { RichText::new(m.date.format("%m/%d").to_string()).weak() });
                        let depth = {
                            let mut d = 0;
                            let mut cur = m.parent;
                            while let Some(p) = cur {
                                d += 1;
                                cur = self.db.memo(p).and_then(|x| x.parent);
                            }
                            d
                        };
                        ui.add_space(depth as f32 * 10.0);
                        // Group name at the right end, title in the remaining space (shortened if long)
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(g) = self.group_name(m) {
                            let room = ui.available_width() * 0.35;
                            ui.label(RichText::new(format!("[{}]", fit_name(ui, &g, room))).small().weak());
                        }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        let mut t = if m.mode == ViewMode::Locked { "🔒".to_string() } else { Db::short_title(m) };
                        if !m.attachments.is_empty() {
                            t = format!("📎{t}");
                        }
                        let t = if m.capture_box { RichText::new(t).color(capbox::INK) } else { RichText::new(t) };
                        if ui.add(egui::Label::new(t).sense(Sense::click()).truncate()).on_hover_text(tr("클릭: 편집")).clicked() {
                            actions.push(Action::EditPop(m.id));
                        }
                        });
                        });
                    });
                });
            }
        });
    }

    /// Schedule bar per group (only groups with start/end dates)
    fn group_schedule(&self, ui: &mut egui::Ui, pid: u64) {
        let p = self.db.project(pid).unwrap();
        let gs: Vec<&Group> = p.groups.iter().filter(|g| g.start.is_some() || g.end.is_some()).collect();
        if gs.is_empty() {
            ui.label(RichText::new(tr("그룹 일정: 관리 창 › 그룹에서 그룹마다 시작/마지막 날짜를 넣으면 여기에 막대로 보입니다.")).small().weak());
            return;
        }
        let today = Local::now().date_naive();
        let mut dates: Vec<NaiveDate> = gs.iter().flat_map(|g| [g.start, g.end]).flatten().collect();
        dates.push(today);
        let lo = *dates.iter().min().unwrap();
        let hi = *dates.iter().max().unwrap();
        let span = ((hi - lo).num_days().max(1)) as f32;
        ui.strong(tr("그룹 일정"));
        let label_w = 130.0;
        let row_h = 20.0;
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, row_h * gs.len() as f32 + 18.0), Sense::hover());
        let painter = ui.painter_at(rect);
        let bar_w = w - label_w - 10.0;
        let x_of = |d: NaiveDate| rect.min.x + label_w + bar_w * ((d - lo).num_days() as f32 / span);
        for (i, g) in gs.iter().enumerate() {
            let y = rect.min.y + i as f32 * row_h;
            painter.text(egui::pos2(rect.min.x, y + row_h / 2.0), egui::Align2::LEFT_CENTER, fit_text(ui, &g.name, 12.0, label_w - 8.0), FontId::proportional(12.0), Color32::from_gray(60));
            let (a, b) = (g.start.unwrap_or(lo), g.end.unwrap_or(hi));
            let col = c(GROUP_COLORS[g.color % GROUP_COLORS.len()].1);
            let r = egui::Rect::from_min_max(egui::pos2(x_of(a), y + 3.0), egui::pos2(x_of(b).max(x_of(a) + 4.0), y + row_h - 3.0));
            painter.rect(r, 3.0, col, Stroke::new(1.0, darker(col, 0.7)), egui::StrokeKind::Inside);
            let txt = format!("{} ~ {}", g.start.map(|d| d.format("%m/%d").to_string()).unwrap_or("?".into()), g.end.map(|d| d.format("%m/%d").to_string()).unwrap_or("?".into()));
            painter.text(r.left_center() + Vec2::new(4.0, 0.0), egui::Align2::LEFT_CENTER, txt, FontId::proportional(10.0), Color32::from_gray(70));
        }
        let ty = rect.min.y + row_h * gs.len() as f32;
        let tx = x_of(today);
        painter.line_segment([egui::pos2(tx, rect.min.y), egui::pos2(tx, ty)], Stroke::new(1.0, Color32::from_rgb(175, 70, 70)));
        // Dates at the bottom: keep 'today' inside, and skip the end dates that would overlap it (if an end is today, add the date to 'today')
        let small = FontId::proportional(10.0);
        let red = Color32::from_rgb(175, 70, 70);
        let (x0, x1) = (rect.min.x + label_w, rect.max.x - 10.0);
        let put = |t: String, col: Color32| painter.layout_no_wrap(t, small.clone(), col);
        let now = put(if today == lo || today == hi { format!("{} {today}", tr("오늘")) } else { tr("오늘").to_string() }, red);
        let nx = (tx - now.size().x / 2.0).min(x1 - now.size().x).max(x0);
        let span_now = (nx - 6.0, nx + now.size().x + 6.0);
        painter.galley(egui::pos2(nx, ty + 2.0), now, red);
        let (gl, gh) = (put(lo.to_string(), Color32::GRAY), put(hi.to_string(), Color32::GRAY));
        if x0 + gl.size().x < span_now.0 {
            painter.galley(egui::pos2(x0, ty + 2.0), gl, Color32::GRAY);
        }
        if x1 - gh.size().x > span_now.1 {
            painter.galley(egui::pos2(x1 - gh.size().x, ty + 2.0), gh, Color32::GRAY);
        }
    }

    fn groups_tab(&mut self, ui: &mut egui::Ui) {
        let Some(pid) = self.manage_project else { return };
        ui.label(RichText::new(tr("그룹이 다른 메모 사이에는 구분선이 생기고, 배경색이 그룹색으로 표시됩니다 (메모 배경을 ‘자동’으로 둔 경우). 시작/마지막 날짜는 비워 두어도 됩니다.")).weak());
        let mut del = None;
        let mut changed = false;
        scroll_x(ui, "groups_scroll", |ui| {
            let p = self.db.project_mut(pid).unwrap();
            for (i, g) in p.groups.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    changed |= ui.add_sized([140.0, 22.0], egui::TextEdit::singleline(&mut g.name)).changed();
                    let bufs = self.group_date_bufs.entry(g.id).or_insert_with(|| {
                        (g.start.map(|d| d.to_string()).unwrap_or_default(), g.end.map(|d| d.to_string()).unwrap_or_default())
                    });
                    for (k, buf) in [&mut bufs.0, &mut bufs.1].into_iter().enumerate() {
                        let hint = if k == 0 { tr("시작일") } else { tr("마지막일") };
                        let r = ui.add(egui::TextEdit::singleline(buf).hint_text(hint).desired_width(110.0));
                        let parsed = if buf.trim().is_empty() { Some(None) } else { NaiveDate::parse_from_str(buf.trim(), "%Y-%m-%d").ok().map(Some) };
                        match parsed {
                            Some(v) => {
                                let slot = if k == 0 { &mut g.start } else { &mut g.end };
                                if *slot != v {
                                    *slot = v;
                                    changed = true;
                                }
                            }
                            None => {
                                r.on_hover_text(tr("날짜 형식: 2026-12-07 (비워 두어도 됨)"));
                                ui.label(RichText::new("!").color(DARK_RED));
                            }
                        }
                        if k == 0 {
                            ui.label("~");
                        }
                    }
                    for (ci, (name, rgb)) in GROUP_COLORS.iter().enumerate() {
                        if ui.add(egui::Button::new(RichText::new("■").color(c(*rgb)).size(18.0)).selected(g.color == ci)).on_hover_text(tr(name)).clicked() {
                            g.color = ci;
                            changed = true;
                        }
                    }
                    if ui.button(tr("삭제")).clicked() {
                        del = Some(i);
                    }
                });
            }
        });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.new_group);
            if ui.button(tr("＋ 그룹 추가")).clicked() && !self.new_group.trim().is_empty() {
                let n = self.new_group.trim().to_string();
                self.db.add_group(pid, &n);
                self.new_group.clear();
                changed = true;
            }
        });
        if let Some(i) = del {
            let gid = self.db.project_mut(pid).unwrap().groups.remove(i).id;
            for m in self.db.memos.iter_mut().filter(|m| m.group == Some(gid)) {
                m.group = None;
            }
            changed = true;
        }
        if changed {
            self.touch();
        }
    }

    fn projects_tab(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        ui.label(RichText::new(tr("메모판마다 화면에 메모 창이 하나씩 뜹니다. 창의 제목줄이나 빈 곳을 우클릭하면 메뉴가 나옵니다.")).weak());
        ui.add_space(4.0);
        scroll_x(ui, "projlist_scroll", |ui| {
        egui::Grid::new("projlist").striped(true).num_columns(5).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.strong(tr("창 표시"));
            ui.strong(tr("이름"));
            ui.strong(tr("색"));
            ui.strong(tr("순서"));
            ui.strong(tr("삭제"));
            ui.end_row();
            for pid in self.sorted_projects() {
                let p = self.db.project(pid).unwrap().clone();
                let mut vis = p.visible;
                if ui.checkbox(&mut vis, "").changed() {
                    self.db.project_mut(pid).unwrap().visible = vis;
                    self.touch();
                }
                let mut name = p.name.clone();
                if ui.add_sized([200.0, 22.0], egui::TextEdit::singleline(&mut name)).changed() && !name.trim().is_empty() {
                    self.db.project_mut(pid).unwrap().name = name;
                    self.touch();
                }
                // Two rows of colors in one cell (as separate cells they would take two columns and misalign the header)
                match ui.vertical(|ui| swatches(ui, &NOTE_COLORS, if p.custom_color.is_some() { None } else { Some(p.color) }, p.custom_color, project_fill(&p), false, Id::new(("mprojpick", pid)))).inner {
                    Some(Pick::Preset(i)) => actions.push(Action::ProjColor(pid, i)),
                    Some(Pick::Custom(rgb)) => actions.push(Action::ProjCustomColor(pid, rgb)),
                    None => {}
                }
                ui.horizontal(|ui| {
                    if ui.small_button("▲").clicked() {
                        actions.push(Action::ProjUp(pid));
                    }
                    if ui.small_button("▼").clicked() {
                        actions.push(Action::ProjDown(pid));
                    }
                });
                // In two rows so long languages do not exceed the window width (the color picker has two rows too, so the height is equal)
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                    if ui.button(tr("내보내기")).on_hover_text(tr("마크다운(.md) 파일로 내보내기")).clicked() {
                        actions.push(Action::ExportMd(pid));
                    }
                    if ui.button(tr("휴지통으로")).clicked() {
                        actions.push(Action::ProjTrash(pid));
                    }
                    });
                    if ui.button(RichText::new(tr("완전히 삭제")).color(DARK_RED)).clicked() {
                        actions.push(Action::ProjPurge(pid));
                    }
                });
                ui.end_row();
            }
        });
        });
        ui.add_space(6.0);
        if ui.button(tr("＋ 새 메모판")).clicked() {
            actions.push(Action::NewProject);
        }
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let before = self.db.settings.clone();
        {
            let s = &mut self.db.settings;
            scroll_x(ui, "settings_scroll", |ui| {
            egui::Grid::new("settings").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label(tr("메모 한 개 글자 수 제한"));
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut s.char_limit).range(500..=200_000).speed(100));
                    ui.label(RichText::new(trf("≈ A4 {}장", &[&format!("{:.1}", s.char_limit as f32 / 2000.0)])).weak());
                });
                ui.end_row();
                ui.label(tr("새 메모 기본"));
                egui::ComboBox::from_id_salt("defmode").selected_text(s.default_mode.label()).show_ui(ui, |ui| {
                    for v in ViewMode::ALL {
                        ui.selectable_value(&mut s.default_mode, v, v.label());
                    }
                });
                ui.end_row();
                ui.label(tr("메모 창 위치"));
                egui::ComboBox::from_id_salt("level").selected_text(s.note_level.label()).show_ui(ui, |ui| {
                    for v in NoteLevel::ALL {
                        ui.selectable_value(&mut s.note_level, v, v.label());
                    }
                });
                ui.end_row();
                ui.label(tr("화면 확대"));
                ui.add(egui::Slider::new(&mut s.zoom, 0.7..=2.0).step_by(0.05));
                ui.end_row();
                ui.label(if crate::i18n::is_en() { "Language".to_string() } else { format!("{} / Language", tr("언어")) });
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("lang").selected_text(crate::i18n::lang_name(&s.lang)).height(420.0).show_ui(ui, |ui| {
                        // Language names are written in their own scripts, some of which (简 etc.) are missing from the Korean font
                        crate::fonts::ensure_text(ui.ctx(), crate::i18n::LANGS.iter().map(|(_, n)| *n));
                        // Two columns so all 17 are visible without scrolling
                        egui::Grid::new("lang_grid").num_columns(2).show(ui, |ui| {
                            for (i, (code, name)) in crate::i18n::LANGS.iter().enumerate() {
                                ui.selectable_value(&mut s.lang, code.to_string(), *name);
                                if i % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                    });
                    ui.label(RichText::new(tr("트레이 메뉴는 다시 시작하면 바뀜")).small().weak());
                });
                ui.end_row();
                ui.label(tr("시작할 때 자동 실행"));
                {
                    let mut on = self.autostart_on;
                    if ui.checkbox(&mut on, tr("컴퓨터에 로그인하면 matdol memo 가 저절로 시작됩니다")).changed() {
                        match crate::autostart::set(on) {
                            Ok(()) => self.autostart_on = on,
                            Err(e) => self.status = trf("자동 실행 설정을 바꾸지 못했습니다: {}", &[&e]),
                        }
                    }
                }
                ui.end_row();
                ui.label(tr("창 끌 때 자석처럼 붙기"));
                ui.checkbox(&mut s.snap, tr("다른 메모판·화면 가장자리에 붙음"));
                ui.end_row();
                ui.label(tr("기본 글꼴"));
                ui.horizontal(|ui| {
                    let cur = (s.default_font as usize).min(crate::fonts::FONT_CHOICES.len() - 1);
                    egui::ComboBox::from_id_salt("deffont").selected_text(tr(crate::fonts::FONT_CHOICES[cur].0)).show_ui(ui, |ui| {
                        for (i, (name, _)) in crate::fonts::FONT_CHOICES.iter().enumerate() {
                            ui.selectable_value(&mut s.default_font, i as u8, tr(name));
                        }
                    });
                    ui.label(RichText::new(tr("메모마다 우클릭 › 글꼴 로 따로 정할 수 있음")).small().weak());
                });
                ui.end_row();
                ui.label(tr("목록에서 Shift+Enter"));
                ui.checkbox(&mut s.shift_enter_item, tr("Enter 처럼 새 항목 만들기 (끄면 같은 항목 안에서 줄바꿈)"));
                ui.end_row();
            });
            });
            ui.separator();
        }
        // Data folder: notes (data.json), attachments and backups all live here
        {
            let cur = data_dir();
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("저장 폴더"));
                ui.label(RichText::new(cur.display().to_string()).monospace().size(11.5));
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("📂 열기")).clicked() {
                    open_path(&cur.to_string_lossy());
                }
                if ui.button(tr("다른 폴더로 옮기기…")).clicked() {
                    if let Some(d) = rfd::FileDialog::new().set_title(tr("저장 폴더 고르기")).pick_folder() {
                        self.change_data_dir(&d);
                    }
                }
                if cur != home_dir() && ui.button(tr("기본 폴더로")).clicked() {
                    self.change_data_dir(&home_dir());
                }
            });
            ui.label(RichText::new(tr("옮기면 메모·첨부·백업을 새 폴더로 복사하고 그 폴더를 씁니다. 예전 폴더의 파일은 지우지 않습니다.")).small().weak());
        }
        let s = self.db.settings.clone();
        if (s.zoom - before.zoom).abs() > 0.001 {
            ctx.set_zoom_factor(s.zoom);
        }
        if s.char_limit != before.char_limit
            || s.note_level != before.note_level
            || s.default_mode != before.default_mode
            || s.master_pw != before.master_pw
            || s.lock_all_with_master != before.lock_all_with_master
            || (s.zoom - before.zoom).abs() > 0.001
            || s.lang != before.lang
            || s.snap != before.snap
            || s.default_font != before.default_font
            || s.shift_enter_item != before.shift_enter_item
        {
            crate::i18n::set_lang(&s.lang);
            crate::fonts::ensure_lang(ui.ctx(), &s.lang);
            self.touch();
        }
    }

    fn confirm_modal(&mut self, ctx: &egui::Context) {
        let Some(cf) = &self.confirm else { return };
        let text = match cf {
            Confirm::PurgeMemo(id) => {
                let n = self.db.subtree(*id).len() - 1;
                let t = self.db.memo(*id).map(Db::short_title).unwrap_or_default();
                if n > 0 {
                    trf("‘{}’와 하위 메모 {}개를 완전히 지울까요?\n되살릴 수 없습니다.{}", &[&t, &n, &""])
                } else {
                    trf("‘{}’를 완전히 지울까요?\n되살릴 수 없습니다.{}", &[&t, &""])
                }
            }
            Confirm::PurgeProject(id) => trf("메모판 ‘{}’와 모든 메모를 완전히 지울까요?", &[&self.db.project(*id).map(|p| p.name.clone()).unwrap_or_default()]),
            Confirm::EmptyTrash => tr("휴지통을 비울까요? 되살릴 수 없습니다.").into(),
            Confirm::RemoveAtt(id, i) => match self.db.memo(*id).and_then(|m| m.attachments.get(*i)) {
                Some(a) if a.linked => trf("@{} ({}) 연결을 뺄까요?\n원래 파일은 지우지 않습니다.", &[&a.label, &a.orig_name]),
                Some(a) => {
                    let mut t = trf("@{} ({})를 지울까요?\n이 메모가 만든 파일이라 파일도 함께 지워집니다.", &[&a.label, &a.orig_name]);
                    // Tell the user if another note uses the same file (e.g. capture collection ↔ the note that was being edited)
                    let others: Vec<String> = self.db.memos.iter().filter(|m| m.id != *id && m.attachments.iter().any(|b| b.path == a.path)).map(|m| Db::short_title(m)).collect();
                    if !others.is_empty() {
                        t.push('\n');
                        t.push_str(&trf("같은 그림을 쓰는 ‘{}’에서도 함께 지워집니다.", &[&others.join("’, ‘")]));
                    }
                    t
                }
                None => String::new(),
            },
            Confirm::ClearCaptures(id) => {
                let atts = self.db.memo(*id).map(|m| m.attachments.clone()).unwrap_or_default();
                let mut t = trf("캡처 모음의 파일 {}개를 모두 지울까요?\n파일도 함께 지워지며 되살릴 수 없습니다.", &[&atts.len()]);
                let others: Vec<String> = self.db.memos.iter().filter(|m| m.id != *id && m.attachments.iter().any(|b| atts.iter().any(|a| !a.linked && a.path == b.path))).map(Db::short_title).collect();
                if !others.is_empty() {
                    let more = if others.len() > 3 { "…" } else { "" };
                    t.push('\n');
                    t.push_str(&trf("같은 그림을 쓰는 ‘{}’에서도 함께 지워집니다.", &[&format!("{}{more}", others[..others.len().min(3)].join("’, ‘"))]));
                }
                t
            }
        };
        let title = if matches!(cf, Confirm::ClearCaptures(..)) { tr("모두 지우기") } else if matches!(cf, Confirm::RemoveAtt(..)) { tr("첨부 지우기") } else { tr("완전히 지우기") };
        // Attachment files that can be deleted on permanent delete (only copies made by the note; dropped, linked originals always stay)
        let owned: usize = match cf {
            Confirm::PurgeMemo(id) => self.db.owned_files(*id),
            Confirm::PurgeProject(p) => self.db.memos.iter().filter(|m| m.project == *p && m.parent.is_none()).map(|m| self.db.owned_files(m.id)).sum(),
            Confirm::EmptyTrash => {
                let tp: Vec<u64> = self.db.projects.iter().filter(|p| p.trashed.is_some()).map(|p| p.id).collect();
                self.db.memos.iter().filter(|m| m.trashed.is_some() || tp.contains(&m.project)).map(|m| m.attachments.iter().filter(|a| !a.linked).count()).sum()
            }
            Confirm::RemoveAtt(..) | Confirm::ClearCaptures(..) => 0,
        };
        let mut purge_files = self.purge_files;
        let mut result = None;
        const W: f32 = 440.0;
        let size = self.fitted("confirm", [W, 170.0]);
        let mut want = size;
        let builder = egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size(size)
            .with_resizable(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_icon(crate::tray::app_icon_data());
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("confirm"), builder, |ui, _class| {
            if ui.ctx().input(|i| i.viewport().close_requested()) {
                result = Some(false);
            }
            egui::CentralPanel::default().show(ui, |ui| {
            want = crate::chrome::fit_body(ui, W, 0.0, |ui| {
            ui.heading(title);
            ui.label(text.as_str());
            if owned > 0 {
                ui.add_space(4.0);
                ui.checkbox(&mut purge_files, trf("첨부 파일 {}개도 함께 지우기", &[&owned]));
                ui.label(RichText::new(tr("끄면 파일은 저장 폴더의 attachments 에 남습니다. 끌어다 놓아 연결만 한 원래 파일은 늘 그대로 둡니다.")).small().weak());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(RichText::new(tr("지우기")).color(DARK_RED)).clicked() {
                    result = Some(true);
                }
                if ui.button(tr("취소")).clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    result = Some(false);
                }
            });
            });
            });
        });
        self.fit_to(ctx, "confirm", want);
        self.purge_files = purge_files;
        if let Some(yes) = result {
            if yes {
                let files = purge_files || owned == 0;
                let mut msg = tr("지웠습니다.").to_string();
                match self.confirm.take().unwrap() {
                    Confirm::PurgeMemo(id) => {
                        let ids = self.db.subtree(id);
                        self.editors.retain(|e| !ids.contains(e));
                        self.db.purge_memo(id, files);
                    }
                    Confirm::PurgeProject(id) => self.db.purge_project(id, files),
                    Confirm::ClearCaptures(id) => {
                        let (done, left) = self.db.clear_capture_box(id);
                        if left > 0 {
                            msg = trf("{}개를 지웠습니다. {}개는 다른 프로그램이 쓰고 있어 지우지 못했습니다.", &[&done, &left]);
                        }
                    }
                    Confirm::RemoveAtt(id, i) => {
                        if let Some(m) = self.db.memo_mut(id) {
                            if i < m.attachments.len() {
                                let a = m.attachments.remove(i);
                                // Remove the image placeholders (![imgN]) from the body too (do not leave them as text)
                                m.strip_image_tag(&a.label);
                                if !a.linked {
                                    let _ = remove_att_file(&a.path);
                                    // Also drop references from other notes that point to the same file (capture collection ↔ edited note)
                                    self.db.drop_refs(&a.path);
                                    for mid in self.db.memos.iter().map(|m| m.id).collect::<Vec<_>>() {
                                        remove_empty_att_dir(mid);
                                    }
                                }
                            }
                        }
                    }
                    Confirm::EmptyTrash => {
                        let ps: Vec<u64> = self.db.projects.iter().filter(|p| p.trashed.is_some()).map(|p| p.id).collect();
                        for p in ps {
                            self.db.purge_project(p, files);
                        }
                        let ms: Vec<u64> = self.db.memos.iter().filter(|m| m.trashed.is_some()).map(|m| m.id).collect();
                        for m in ms {
                            if self.db.memo(m).is_some() {
                                self.db.purge_memo(m, files);
                            }
                        }
                    }
                }
                self.status = msg;
                self.touch();
            } else {
                self.confirm = None;
            }
        }
    }

    fn keyboard(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if ctx.memory(|m| m.focused().is_some()) || self.confirm.is_some() {
            return;
        }
        let Some(sel) = self.selected else { return };
        if self.db.memo(sel).map(|m| m.trashed.is_some()).unwrap_or(true) {
            return;
        }
        // The Delete key does not delete notes (people lost notes while deleting text; use the context menu)
        let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
        if enter {
            actions.push(Action::Edit(sel));
        }
    }

    /// Replace ![imgN] in copied text with real images and put it on the clipboard.
    /// - Text + images: HTML (images embedded) + plain text. Programs that cannot take images get the plain text
    /// - A single image only: the image itself
    /// Copy from a menu: put it on the clipboard right away (without waiting for the next frame)
    fn put_clipboard(&mut self, t: &str, from: Option<u64>) {
        let done = t.contains("![") && self.copy_rich(t, from);
        if !done {
            clip_text(t);
        }
    }

    fn copy_rich(&mut self, raw: &str, from: Option<u64>) -> bool {
        // Find which note the text belongs to (image names are per note: if several notes contain the same text, prefer the one in view)
        let first: Vec<u64> = [from, self.inline_edit, self.selected].into_iter().flatten().collect();
        let memo = first
            .iter()
            .filter_map(|id| self.db.memo(*id))
            .chain(self.db.memos.iter())
            .filter(|m| m.trashed.is_none() && !m.attachments.is_empty())
            .find(|m| m.body.contains(raw) || format!("{}\n{}", m.title, m.body) == raw || raw.contains(&m.body) && !m.body.is_empty());
        let Some(m) = memo else { return false };
        let imgs: Vec<(String, String)> = m.attachments.iter().filter(|a| is_image_path(&a.path)).map(|a| (a.label.clone(), a.path.clone())).collect();
        let chars: Vec<char> = raw.chars().collect();
        let labels: Vec<(String, bool)> = imgs.iter().map(|(l, _)| (l.clone(), true)).collect();
        let toks: Vec<(usize, usize, String)> = body_tokens(&chars, &labels).into_iter().filter(|t| t.2 == 3).map(|t| (t.0, t.1, t.3)).collect();
        if toks.is_empty() {
            return false;
        }
        let path_of = |name: &str| imgs.iter().find(|(l, _)| l == name).map(|(_, p)| p.clone());
        // Only one image was selected
        if toks.len() == 1 && raw.trim() == chars[toks[0].0..toks[0].1].iter().collect::<String>() {
            #[cfg(windows)]
            {
                if let Some(p) = path_of(&toks[0].2) {
                    if crate::winclip::set_rich("", "", &[p]) {
                        self.status = tr("그림을 복사했습니다.").into();
                    }
                }
                return true;
            }
            #[cfg(not(windows))]
            {
                let Ok(mut cb) = arboard::Clipboard::new() else { return false };
                if let Some(im) = path_of(&toks[0].2).and_then(|p| image::open(p).ok()) {
                    let rgba = im.to_rgba8();
                    let (w, h) = (rgba.width() as usize, rgba.height() as usize);
                    let _ = cb.set_image(arboard::ImageData { width: w, height: h, bytes: rgba.into_raw().into() });
                    self.status = tr("그림을 복사했습니다.").into();
                }
                return true;
            }
        }
        // Text + images → HTML
        // For text-only fields: the text without image placeholders (collapse double spaces)
        let text_only = {
            let mut t = String::new();
            let mut i = 0;
            for (a, b, _) in &toks {
                t.extend(chars[i..*a].iter());
                i = *b;
            }
            t.extend(chars[i..].iter());
            t.split('\n').map(|l| {
                let lead = l.len() - l.trim_start().len();
                let mut body = l[lead..].to_string();
                while body.contains("  ") {
                    body = body.replace("  ", " ");
                }
                format!("{}{}", &l[..lead], body.trim_end())
            }).collect::<Vec<_>>().join("\n").trim_matches('\n').to_string()
        };
        let plain = listedit::to_plain(&text_only).trim().to_string();
        // Each image is one private-use character while the lists are built, then becomes an <img>
        let mut marked = String::new();
        let mut i = 0;
        for (k, (a, b, _)) in toks.iter().enumerate() {
            marked.extend(chars[i..*a].iter());
            marked.extend(char::from_u32(0xF0000 + k as u32));
            i = *b;
        }
        marked.extend(chars[i..].iter());
        let mut html = format!("<div style=\"font-family:sans-serif\">{}</div>", listedit::to_html(&marked));
        for (k, (a, b, name)) in toks.iter().enumerate() {
            let img = match path_of(name) {
                Some(p) => std::fs::read(&p).map(|bytes| {
                    let ext = std::path::Path::new(&p).extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase();
                    let mime = match ext.as_str() {
                        "jpg" | "jpeg" => "image/jpeg",
                        "gif" => "image/gif",
                        "bmp" => "image/bmp",
                        _ => "image/png",
                    };
                    format!("<img alt=\"{}\" src=\"data:{mime};base64,{}\">", html_escape(name), base64(&bytes))
                }).unwrap_or_default(),
                None => html_escape(&chars[*a..*b].iter().collect::<String>()),
            };
            html = html.replace(char::from_u32(0xF0000 + k as u32).unwrap_or_default(), &img);
        }
        #[cfg(windows)]
        {
            // Text + HTML + images (first image as PNG/DIB, and a file list if there are several) in one go
            let paths: Vec<String> = toks.iter().filter_map(|t| path_of(&t.2)).collect();
            if crate::winclip::set_rich(&plain, &html, &paths) {
                self.status = tr("그림까지 함께 복사했습니다.").into();
            }
        }
        #[cfg(not(windows))]
        {
            let Ok(mut cb) = arboard::Clipboard::new() else { return false };
            let _ = cb.set_html(html, Some(plain.clone()));
            self.status = tr("그림까지 함께 복사했습니다.").into();
        }
        // Helper window for places that need text and images pasted separately (such as Claude's input box)
        let images: Vec<(String, String)> = toks.iter().filter_map(|t| path_of(&t.2).map(|p| (t.2.clone(), p))).collect();
        if !plain.is_empty() && !images.is_empty() {
            self.clip_helper = Some(ClipHelper { text: text_only, images, done: vec![], at: Instant::now(), pos: self.last_ptr.unwrap_or(egui::pos2(200.0, 200.0)) + Vec2::new(12.0, 12.0), seq: self.clip_seq() });
        }
        true
    }

    fn clip_seq(&self) -> u64 {
        self.clip_helper.as_ref().map(|h| h.seq + 1).unwrap_or(1)
    }

    /// Helper for copying text and images separately: ① copy text → paste → ② copy image → paste ...
    fn clip_helper_window(&mut self, ctx: &egui::Context) {
        let Some(h) = &self.clip_helper else { return };
        if h.at.elapsed().as_secs() > 180 {
            self.clip_helper = None;
            return;
        }
        let n = h.images.len();
        const W: f32 = 250.0;
        let size = self.fitted("cliphelper", [W, 74.0 + 26.0 * (n as f32 + 1.0)]);
        let mut want = size;
        let builder = egui::ViewportBuilder::default()
            .with_title(tr("matdol memo 복사 도우미"))
            .with_decorations(false)
            .with_taskbar(false)
            .with_resizable(false)
            .with_position(h.pos)
            .with_inner_size(size)
            .with_window_level(egui::WindowLevel::AlwaysOnTop);
        let mut pick: Option<usize> = None; // 0 = text, 1.. = images
        let mut close = false;
        let (seq, done) = (h.seq, h.done.clone());
        let labels: Vec<String> = h.images.iter().map(|x| x.0.clone()).collect();
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of(("cliphelper", seq)), builder, |ui, _| {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(Color32::from_rgb(250, 250, 250)).stroke(Stroke::new(1.0, Color32::from_gray(170))).inner_margin(8))
                .show(ui, |ui| {
                    want = crate::chrome::fit_body(ui, W, 0.0, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tr("글·그림 나눠 붙이기")).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new("×").frame(false)).on_hover_text(tr("닫기")).clicked() {
                                close = true;
                            }
                        });
                    });
                    ui.label(RichText::new(tr("Claude처럼 그림이 있으면 글을 안 받는 곳: 하나씩 복사해서 붙이세요")).small().weak());
                    let mark = |k: usize| if done.contains(&k) { "✓ " } else { "" };
                    if ui.add_sized([ui.available_width(), 22.0], egui::Button::new(trf("{}① 글만 복사", &[&mark(0)]))).clicked() {
                        pick = Some(0);
                    }
                    for (i, l) in labels.iter().enumerate() {
                        if ui.add_sized([ui.available_width(), 22.0], egui::Button::new(trf("{}{} 그림 복사 ({})", &[&mark(i + 1), &char::from_u32(0x2461 + i as u32).unwrap_or('•'), &l]))).clicked() {
                            pick = Some(i + 1);
                        }
                    }
                    });
                });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        });
        self.fit_to(ctx, "cliphelper", want);
        if close {
            self.clip_helper = None;
            return;
        }
        if let (Some(k), Some(h)) = (pick, self.clip_helper.as_mut()) {
            if k == 0 {
                clip_text(&h.text);
            } else if let Some((_, p)) = h.images.get(k - 1) {
                #[cfg(windows)]
                {
                    crate::winclip::set_rich("", "", &[p.clone()]);
                }
                #[cfg(not(windows))]
                if let (Ok(mut cb), Ok(im)) = (arboard::Clipboard::new(), image::open(p)) {
                    let rgba = im.to_rgba8();
                    let (w, hh) = (rgba.width() as usize, rgba.height() as usize);
                    let _ = cb.set_image(arboard::ImageData { width: w, height: hh, bytes: rgba.into_raw().into() });
                }
            }
            if !h.done.contains(&k) {
                h.done.push(k);
            }
            h.at = Instant::now();
            if h.done.len() > h.images.len() {
                // Close shortly after everything was copied
                h.at = Instant::now() - std::time::Duration::from_secs(170);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }

    fn quit(&mut self) {
        for _ in 0..5 {
            if self.db.save().is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        std::process::exit(0);
    }
}

fn self_fill(m: &Memo) -> Color32 {
    if let Some(x) = m.bg_custom {
        c(x)
    } else if m.bg_color > 0 && m.bg_color < BG_COLORS.len() {
        c(BG_COLORS[m.bg_color].1)
    } else {
        Color32::WHITE
    }
}

impl eframe::App for MemoApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        DEFAULT_FONT.store(self.db.settings.default_font, std::sync::atomic::Ordering::Relaxed);
        SHIFT_ENTER_ITEM.store(self.db.settings.shift_enter_item, std::sync::atomic::Ordering::Relaxed);
        while let Ok(cmd) = self.tray.rx.try_recv() {
            match cmd {
                TrayCmd::Quit => {
                    self.quit();
                    return;
                }
                TrayCmd::NewProject => {
                    self.notes_hidden = false;
                    let id = self.new_project();
                    self.renaming = Some((id, String::new()));
                    self.rename_focus = true;
                    self.touch();
                }
                TrayCmd::Help => self.help.show_open(),
                TrayCmd::Gather => {
                    self.notes_hidden = false;
                    let ids: Vec<u64> = self.db.projects.iter().filter(|p| p.trashed.is_none() && p.visible).map(|p| p.id).collect();
                    for (i, id) in ids.into_iter().enumerate() {
                        self.gather_board(id, i);
                    }
                    self.touch();
                }
                TrayCmd::Show => {
                    self.show_manage = true;
                    self.focus_manage = true;
                }
                TrayCmd::PinTop => {
                    // Double click: bring the note windows to the front and activate them (not pinned: clicking another program covers them)
                    self.notes_hidden = false;
                    self.pinned_top = false;
                    self.raised = true;
                    self.raised_at = Some(Instant::now());
                    self.raise_seen = false;
                    self.raise_focus = self.db.projects.iter().filter(|p| p.trashed.is_none() && p.visible).map(|p| p.id).collect();
                }
                TrayCmd::Raise => {
                    // Bring note windows to the front: briefly "always on top", then the normal level.
                    // Once a note window was used and focus moved to another program, return to the configured level (desktop etc.)
                    self.notes_hidden = false;
                    self.raised = true;
                    self.raised_at = Some(Instant::now());
                    self.raise_seen = false;
                    self.raise_focus = self.db.projects.iter().filter(|p| p.trashed.is_none() && p.visible).map(|p| p.id).collect();
                }
                TrayCmd::Toggle => {
                    self.notes_hidden = !self.notes_hidden;
                    if self.notes_hidden {
                        self.unlocked.clear();
                    }
                }
            }
            ctx.request_repaint();
        }
        if self.dirty {
            if self.last_change.elapsed().as_millis() > 700 {
                match self.db.save() {
                    Ok(()) => {
                        self.dirty = false;
                        if std::mem::take(&mut self.save_failed) {
                            self.status.clear();
                        }
                    }
                    Err(e) => {
                        // Retry every few seconds until saving works
                        self.status = trf("저장 실패: {}", &[&e]);
                        self.save_failed = true;
                        self.last_change = Instant::now() + std::time::Duration::from_secs(4);
                        ctx.request_repaint_after(std::time::Duration::from_secs(5));
                    }
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(750));
            }
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // The root window is an invisible 1x1 window. All real windows are created from here
        let ctx = ui.ctx().clone();
        if !self.sel_hooked {
            self.sel_hooked = true;
            ctx.add_plugin(SelWatch(self.sel_last.clone()));
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        let mut actions = vec![];
        self.frame_focus = false;
        // Ctrl++ creates a new note instead of zooming
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        if self.glyphs_checked != Some(self.last_change) {
            // So characters of various languages in notes do not show as □
            let texts = self.db.memos.iter().flat_map(|m| [m.title.as_str(), m.body.as_str()]).chain(self.db.projects.iter().map(|p| p.name.as_str()));
            if !crate::fonts::ensure_text(&ctx, texts) {
                self.glyphs_checked = Some(self.last_change);
            }
        }
        self.project_windows(&ctx, &mut actions);
        self.apply(std::mem::take(&mut actions));
        self.editors(&ctx);
        self.settings_windows(&ctx);
        self.transfer_window(&ctx);
        let any_note = !self.notes_hidden && self.db.projects.iter().any(|p| p.trashed.is_none() && p.visible);
        let manage_open = self.show_manage || (!self.tray.ok && !any_note);
        {
            // Forget the initial size of closed windows (they reopen at the remembered size)
            let (eds, mss) = (self.editors.clone(), self.memo_settings.clone());
            self.open_sizes.retain(|k, _| match k.split_once(':') {
                Some(("editor", n)) => n.parse().map(|n: u64| eds.contains(&n)).unwrap_or(false),
                Some(("memoset", n)) => n.parse().map(|n: u64| mss.contains(&n)).unwrap_or(false),
                _ => k != "manage" || manage_open,
            });
        }
        if manage_open {
            self.manage_window(&ctx, &mut actions);
        }
        self.menu_window(&ctx, &mut actions);
        self.apply(actions);
        self.pw_window(&ctx);
        self.confirm_modal(&ctx);
        self.clip_helper_window(&ctx);
        self.capture_tick(&ctx);
        // If a capture just started or ended, paint once more so the hide/show commands go out
        // (with all boards hidden nothing triggered a repaint, so they never came back)
        if self.capturing() != self.was_capturing {
            ctx.request_repaint();
        }
        let dp = Db::path().display().to_string();
        if self.help.window(&ctx, &dp, open_path, &mut self.db.settings.win_sizes) {
            self.touch();
        }
        // Text containing images was copied: rewrite it as HTML (with images) so other programs can receive them
        let copied: Vec<String> = self.sel_last.lock().map(|mut g| std::mem::take(&mut g.copied)).unwrap_or_default();
        for raw in copied {
            if !self.copy_rich(&raw, None) && listedit::has_list(&raw) {
                clip_text(&raw);
            }
        }
        if let Some(t) = self.copy_out.take() {
            self.put_clipboard(&t, None);
            ctx.request_repaint();
        }
        if self.raised {
            let age = self.raised_at.map(|t| t.elapsed().as_millis()).unwrap_or(10_000);
            if age < 700 {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
            // Ignore the moment right after raising (while the taskbar takes focus) and brief unfocused moments when switching windows
            if age < 1500 {
            } else if self.frame_focus {
                self.raise_seen = true;
                self.raise_lost = None;
            } else if self.raise_seen {
                let t = *self.raise_lost.get_or_insert_with(Instant::now);
                if t.elapsed().as_millis() > 400 {
                    self.raised = false;
                    self.raise_lost = None;
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_millis(450));
                }
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.db.save();
    }
}

// ----------------------------------------------------------------------
// Helpers
// ----------------------------------------------------------------------

/// Minimum width of the recording settings window
const GIF_SETUP_W: f32 = 330.0;

/// Pick list (combo box): never wider than the window, however many or long the items. (value, shown text, selectable)
fn pick_list<T: PartialEq + Copy>(ui: &mut egui::Ui, id: &str, cur: &mut T, items: &[(T, String, bool)]) {
    let shown = items.iter().find(|x| x.0 == *cur).map(|x| x.1.clone()).unwrap_or_default();
    // Width fits the longest item (so it does not change with each choice)
    let font = egui::TextStyle::Button.resolve(ui.style());
    let w = items.iter().map(|x| ui.painter().layout_no_wrap(x.1.clone(), font.clone(), Color32::BLACK).size().x).fold(0.0, f32::max);
    // The open list cannot leave the window: if longer, it scrolls inside
    let room = (ui.ctx().content_rect().height() - 20.0).clamp(60.0, 260.0);
    egui::ComboBox::from_id_salt(id).selected_text(shown).width((w + 44.0).max(170.0)).height(room).show_ui(ui, |ui| {
        for (v, t, on) in items {
            ui.add_enabled_ui(*on, |ui| ui.selectable_value(cur, *v, t.as_str()));
        }
    });
}

/// A table wider than the window: scrolls sideways only when the window is narrowed (so right-hand buttons stay reachable)
fn scroll_x<R>(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let o = egui::ScrollArea::horizontal().id_salt(id).show(ui, add);
    #[cfg(test)]
    cut_tests::note_scroll(ui.ctx(), o.inner_rect);
    o.inner
}

/// Lay out side by side inside one table cell, wrapping at the right edge of the window
fn row_wrapped(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let w = (ui.ctx().content_rect().right() - ui.cursor().left() - 14.0).max(200.0);
    ui.vertical(|ui| {
        ui.set_max_width(w);
        ui.horizontal_wrapped(add);
    });
}

/// Area that scrolls both ways
fn scroll_both<R>(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let o = egui::ScrollArea::both().id_salt(id).show(ui, add);
    #[cfg(test)]
    cut_tests::note_scroll(ui.ctx(), o.inner_rect);
    o.inner
}

/// Manager tab: scrolls vertically if longer than the window
fn tab_scroll(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::ScrollArea::vertical().id_salt("manage_tab").auto_shrink(false).show(ui, add);
}

/// Text shortened to fit width max (ends with … if it overflows)
fn fit_text(ui: &egui::Ui, text: &str, size: f32, max: f32) -> String {
    let font = FontId::proportional(size);
    let wide = |t: &str| ui.painter().layout_no_wrap(t.to_string(), font.clone(), Color32::BLACK).size().x;
    if wide(text) <= max {
        return text.to_string();
    }
    let ch: Vec<char> = text.chars().collect();
    // Binary search for the longest prefix that fits
    let (mut lo, mut hi) = (0, ch.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if wide(&format!("{}…", ch[..mid].iter().collect::<String>())) <= max {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    format!("{}…", ch[..lo].iter().collect::<String>().trim_end())
}

/// Name shown in combo boxes and tables (shortened if too long)
fn fit_name(ui: &egui::Ui, text: &str, max: f32) -> String {
    let size = egui::TextStyle::Button.resolve(ui.style()).size;
    fit_text(ui, text, size, max)
}

/// Input box width at which the whole hint text is visible
fn hint_width(ui: &egui::Ui, hint: &str, min: f32) -> f32 {
    let font = egui::TextStyle::Body.resolve(ui.style());
    (ui.painter().layout_no_wrap(hint.to_string(), font, Color32::BLACK).size().x + 24.0).max(min)
}

impl MemoApp {
    /// Window size fitted to the content (an estimate before it was measured)
    fn fitted(&self, key: &str, first: [f32; 2]) -> Vec2 {
        self.open_sizes.get(&format!("fit_{key}")).copied().unwrap_or(first).into()
    }

    /// Remember the measured content size and use it for the window from the next frame
    fn fit_to(&mut self, ctx: &egui::Context, key: &str, want: Vec2) {
        let new = [want.x, want.y];
        if self.open_sizes.insert(format!("fit_{key}"), new) != Some(new) {
            ctx.request_repaint();
        }
    }

    /// Forget position and size of a closed window
    fn forget(&mut self, pos: &str, key: &str) {
        self.open_sizes.remove(pos);
        self.open_sizes.remove(&format!("fit_{key}"));
    }

    /// Position of a small window next to the mouse: set once on opening and kept on-screen
    fn dialog_pos(&mut self, ctx: &egui::Context, key: &str, size: Vec2) -> egui::Pos2 {
        if let Some(p) = self.open_sizes.get(key) {
            return egui::pos2(p[0], p[1]);
        }
        let at = self.last_ptr.unwrap_or(egui::pos2(300.0, 200.0));
        let area = screen_area(self.native_ppp, at).or_else(|| ctx.input(|i| i.viewport().monitor_size).map(|m| egui::Rect::from_min_size(egui::Pos2::ZERO, m)));
        let mut pos = at + Vec2::new(10.0, 10.0);
        if let Some(a) = area {
            // Leave room in case the content is a bit larger than estimated
            pos = keep_inside(pos, size + Vec2::new(60.0, 40.0), a);
        }
        self.open_sizes.insert(key.into(), [pos.x, pos.y]);
        pos
    }
}

/// Usable window area of the monitor containing the screen point `at` (without the taskbar)
fn screen_area(ppp: f32, at: egui::Pos2) -> Option<egui::Rect> {
    let ppp = ppp.max(0.5);
    let [x, y, w, h] = crate::capture::work_area((at.x * ppp).round() as i32, (at.y * ppp).round() as i32)?;
    Some(egui::Rect::from_min_size(egui::pos2(x as f32 / ppp, y as f32 / ppp), Vec2::new(w as f32 / ppp, h as f32 / ppp)))
}

/// Position moved so a window of the given size fits in area (aligned to the top left if larger)
fn keep_inside(pos: egui::Pos2, size: Vec2, area: egui::Rect) -> egui::Pos2 {
    egui::pos2(pos.x.min(area.right() - size.x).max(area.left()), pos.y.min(area.bottom() - size.y).max(area.top()))
}

/// Magnetic snapping: new position of window rect r aligned with screen or window edges within dist
fn snap_pos(r: egui::Rect, monitor: Option<Vec2>, others: &[egui::Rect], dist: f32) -> Option<egui::Pos2> {
    let mut best_x: Option<f32> = None; // Offset to move by
    let mut best_y: Option<f32> = None;
    let mut consider = |best: &mut Option<f32>, d: f32| {
        if d.abs() <= dist && best.map(|b| d.abs() < b.abs()).unwrap_or(true) {
            *best = Some(d);
        }
    };
    if let Some(m) = monitor {
        consider(&mut best_x, 0.0 - r.left());
        consider(&mut best_x, m.x - r.right());
        consider(&mut best_y, 0.0 - r.top());
        consider(&mut best_y, m.y - r.bottom());
    }
    for o in others {
        let v_near = r.bottom() >= o.top() - dist && r.top() <= o.bottom() + dist;
        let h_near = r.right() >= o.left() - dist && r.left() <= o.right() + dist;
        if v_near {
            consider(&mut best_x, o.right() - r.left()); // My left to the other's right
            consider(&mut best_x, o.left() - r.right()); // My right to the other's left
            consider(&mut best_x, o.left() - r.left()); // Align left edges
            consider(&mut best_x, o.right() - r.right());
        }
        if h_near {
            consider(&mut best_y, o.bottom() - r.top());
            consider(&mut best_y, o.top() - r.bottom());
            consider(&mut best_y, o.top() - r.top());
            consider(&mut best_y, o.bottom() - r.bottom());
        }
    }
    let dx = best_x.unwrap_or(0.0);
    let dy = best_y.unwrap_or(0.0);
    if dx.abs() < 0.5 && dy.abs() < 0.5 {
        return None;
    }
    Some(r.min + Vec2::new(dx, dy))
}

/// Screen capture part of the menu: whole screen / rectangle / repeat last + delay
fn capture_section(ui: &mut egui::Ui, target: CapTarget, has_last: bool, delay: u32, actions: &mut Vec<Action>) {
    if ui.button(tr("📷 화면 전체 캡처")).clicked() {
        actions.push(Action::Capture(target, 0));
        ui.close();
    }
    if icon_button(ui, tr("사각 영역 캡처"), paint_region_icon).clicked() {
        actions.push(Action::Capture(target, 1));
        ui.close();
    }
    if icon_button(ui, tr("창 캡처"), paint_window_icon).clicked() {
        actions.push(Action::Capture(target, 2));
        ui.close();
    }
    if ui.add_enabled(has_last, egui::Button::new(tr("↻ 직전 캡처 반복"))).clicked() {
        actions.push(Action::CaptureRepeat(target));
        ui.close();
    }
    if ui.button(tr("🎞 화면 녹화 (GIF·MP4)…")).clicked() {
        actions.push(Action::GifSetup(target));
        ui.close();
    }
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        ui.label(RichText::new(tr("지연")).small().weak());
        ui.spacing_mut().item_spacing.x = 3.0;
        for d in [0u32, 1, 3, 5, 10] {
            let label = if d == 0 { tr("바로").to_string() } else { trf("{}초", &[&d]) };
            if ui.selectable_label(delay == d, RichText::new(label).small()).clicked() {
                actions.push(Action::CaptureDelay(d));
            }
        }
    });
}

/// Menu button with a hand-drawn icon on the left (icon cell = square of the text size)
fn icon_button(ui: &mut egui::Ui, text: &str, paint: fn(&egui::Painter, egui::Rect, Color32)) -> egui::Response {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let side = (font.size * 1.1).round();
    let mut job = egui::text::LayoutJob::default();
    job.append(text, side + 4.0, egui::TextFormat { font_id: font, color: ui.visuals().text_color(), ..Default::default() });
    let resp = ui.button(job);
    let col = ui.visuals().widgets.style(&resp).text_color();
    let pad = ui.spacing().button_padding.x;
    let r = egui::Rect::from_min_size(egui::pos2(resp.rect.left() + pad, resp.rect.center().y - side / 2.0), Vec2::splat(side));
    paint(ui.painter(), r, col);
    resp
}

/// Rectangle selection icon: dotted rectangle + four corner brackets
fn paint_region_icon(p: &egui::Painter, r: egui::Rect, col: Color32) {
    let r = r.shrink(1.0);
    let k = (r.width() * 0.3).round();
    let st = Stroke::new(1.6, col);
    for (c, dx, dy) in [(r.left_top(), 1.0, 1.0), (r.right_top(), -1.0, 1.0), (r.left_bottom(), 1.0, -1.0), (r.right_bottom(), -1.0, -1.0)] {
        p.line_segment([c, c + Vec2::new(k * dx, 0.0)], st);
        p.line_segment([c, c + Vec2::new(0.0, k * dy)], st);
    }
    // Dotted between the corners
    let thin = Stroke::new(1.0, col.gamma_multiply(0.8));
    let dash = |a: egui::Pos2, b: egui::Pos2| {
        let len = (b - a).length();
        let dir = (b - a) / len.max(1.0);
        let mut t = 0.0;
        while t < len {
            p.line_segment([a + dir * t, a + dir * (t + 2.0).min(len)], thin);
            t += 4.0;
        }
    };
    dash(r.left_top() + Vec2::new(k + 2.0, 0.0), r.right_top() - Vec2::new(k + 1.0, 0.0));
    dash(r.left_bottom() + Vec2::new(k + 2.0, 0.0), r.right_bottom() - Vec2::new(k + 1.0, 0.0));
    dash(r.left_top() + Vec2::new(0.0, k + 2.0), r.left_bottom() - Vec2::new(0.0, k + 1.0));
    dash(r.right_top() + Vec2::new(0.0, k + 2.0), r.right_bottom() - Vec2::new(0.0, k + 1.0));
}

/// Window capture icon: a small window with a title bar
fn paint_window_icon(p: &egui::Painter, r: egui::Rect, col: Color32) {
    let r = egui::Rect::from_center_size(r.center(), Vec2::new(r.width() - 1.0, r.height() * 0.8));
    p.rect_stroke(r, 1.5, Stroke::new(1.3, col), egui::StrokeKind::Inside);
    let bar = egui::Rect::from_min_max(r.min, egui::pos2(r.max.x, r.min.y + (r.height() * 0.28).max(3.0)));
    p.rect_filled(bar, egui::CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 }, col);
}

/// Small heading inside a menu (left-aligned with the button text)
fn menu_caption(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        ui.label(RichText::new(text).small().weak());
    });
}

/// Menu separator: takes no width (so it does not affect measuring), just a line across the window
fn menu_sep(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(1.0, 9.0), Sense::hover());
    let x0 = ui.max_rect().left();
    let x1 = ui.ctx().content_rect().right() - 8.0;
    ui.painter().line_segment([egui::pos2(x0, r.center().y), egui::pos2(x1.max(x0 + 20.0), r.center().y)], Stroke::new(1.0, Color32::from_gray(205)));
}

fn project_menu(ui: &mut egui::Ui, p: &Project, hidden_count: usize, show_hidden: bool, has_last_capture: bool, capture_delay: u32, actions: &mut Vec<Action>) {
    let pid = p.id;
    let mut item = |ui: &mut egui::Ui, label: &str, a: Action| {
        if ui.button(label).clicked() {
            actions.push(a);
            ui.close();
        }
    };
    item(ui, tr("＋ 새 메모"), Action::AddRoot(pid));
    item(ui, tr("📄 새 메모판 만들기"), Action::NewProject);
    menu_sep(ui);
    item(ui, tr("✏ 메모판 이름 바꾸기 (F2)"), Action::ProjRename(pid));
    item(ui, if p.collapsed { tr("▼ 펼치기") } else { tr("▶ 접기") }, Action::ProjToggleCollapse(pid));
    item(ui, if p.always_top { tr("📌 항상 위에 고정 ✓ (누르면 해제)") } else { tr("📌 항상 위에 고정") }, Action::ProjToggleTop(pid));
    if p.always_top {
        item(ui, tr("⤓ 잠깐 뒤로 내리기 (Shift+클릭)"), Action::ProjLower(pid));
    }
    item(ui, if p.hide_title { tr("▽ 제목줄 늘 보이기") } else { tr("△ 제목줄 감추기") }, Action::ProjToggleTitle(pid));
    if hidden_count > 0 {
        let l = if show_hidden { trf("👁 숨긴 메모 {}개 감추기", &[&hidden_count]) } else { trf("👁 숨긴 메모 {}개 보기", &[&hidden_count]) };
        item(ui, &l, Action::ProjToggleHidden(pid));
    }
    menu_caption(ui, tr("창 색"));
    match swatches(ui, &NOTE_COLORS, if p.custom_color.is_some() { None } else { Some(p.color) }, p.custom_color, project_fill(p), false, Id::new(("projpick", pid))) {
        Some(Pick::Preset(i)) => actions.push(Action::ProjColor(pid, i)),
        Some(Pick::Custom(rgb)) => actions.push(Action::ProjCustomColor(pid, rgb)),
        None => {}
    }
    menu_sep(ui);
    capture_section(ui, CapTarget::NewIn(pid), has_last_capture, capture_delay, actions);
    menu_sep(ui);
    let mut item = |ui: &mut egui::Ui, label: &str, a: Action| {
        if ui.button(label).clicked() {
            actions.push(a);
            ui.close();
        }
    };
    item(ui, tr("🗺 메모 맵"), Action::ProjManage(pid, ManageTab::Map));
    item(ui, tr("📅 타임라인"), Action::ProjManage(pid, ManageTab::Timeline));
    item(ui, tr("🏷 그룹 관리"), Action::ProjManage(pid, ManageTab::Groups));
    item(ui, tr("📋 전체 메모판 관리"), Action::ProjManage(pid, ManageTab::Projects));
    item(ui, tr("🗑 휴지통"), Action::ProjManage(pid, ManageTab::Trash));
    item(ui, tr("⚙ 설정"), Action::ProjManage(pid, ManageTab::Settings));
    item(ui, tr("❓ 설명 / 정보 (F1)"), Action::Help);
    menu_sep(ui);
    item(ui, tr("📝 마크다운으로 내보내기"), Action::ExportMd(pid));
    item(ui, tr("— 이 창 숨기기"), Action::ProjHide(pid));
    item(ui, tr("🗑 메모판 삭제 (휴지통으로)"), Action::ProjTrash(pid));
    if ui.button(RichText::new(tr("✖ 메모판 완전히 삭제…")).color(DARK_RED)).clicked() {
        actions.push(Action::ProjPurge(pid));
        ui.close();
    }
    menu_sep(ui);
    if ui.button(tr("종료")).clicked() {
        actions.push(Action::Quit);
        ui.close();
    }
}

fn lerp_col(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// Rectangle background: darkest (b) slightly left of the bottom right corner, getting lighter away from it, a at the top left.
/// Drawn smoothly by coloring each vertex of a fine grid
fn paint_gradient(p: &egui::Painter, r: egui::Rect, a: Color32, b: Color32) {
    const N: usize = 16;
    // Darkest point: 60px left of the bottom right corner (at most the center for narrow windows)
    let dark = egui::pos2((r.right() - 60.0).max(r.center().x), r.bottom());
    let far = (r.left_top() - dark).length().max(1.0);
    let mut mesh = egui::Mesh::default();
    for j in 0..=N {
        for i in 0..=N {
            let pt = egui::pos2(r.left() + r.width() * i as f32 / N as f32, r.top() + r.height() * j as f32 / N as f32);
            // Concentrate the dark area at the bottom center (within 70% of the distance, darkening faster toward the center)
            let k = (1.0 - ((pt - dark).length() / (far * 0.7)).clamp(0.0, 1.0)).powf(1.6);
            mesh.colored_vertex(pt, a.lerp_to_gamma(b, k));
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
    p.add(egui::Shape::mesh(mesh));
}

fn darker(col: Color32, f: f32) -> Color32 {
    Color32::from_rgb((col.r() as f32 * f) as u8, (col.g() as f32 * f) as u8, (col.b() as f32 * f) as u8)
}

/// The ☰ menu at the top right of the editor
/// Context needed by the note menu (the context menu and the ☰ menu share it)
struct MemoMenuInfo {
    has_children: bool,
    groups: Vec<Group>,
    has_sel: bool,
    /// Editing (☰, or right click while editing)
    editing: bool,
    /// Editing inside the board window
    inline: bool,
    char_limit: usize,
    has_last_capture: bool,
    capture_delay: u32,
    default_font: u8,
}

fn memo_menu(ui: &mut egui::Ui, m: &Memo, info: &MemoMenuInfo, actions: &mut Vec<Action>) {
    let id = m.id;
    // ---- Edit and copy
    if info.editing {
        if ui.add(egui::Button::new(tr("등록하고 닫기")).shortcut_text("Ctrl+S")).clicked() {
            actions.push(Action::EditorDone(id));
            ui.close();
        }
    } else if !m.capture_box && ui.add(egui::Button::new(tr("✏ 편집")).shortcut_text(tr("누르기/Enter"))).clicked() {
        actions.push(Action::Edit(id));
        ui.close();
    }
    let bx = m.capture_box;
    if !bx && (!info.editing || info.inline) && ui.button(tr("큰 창으로 열기")).clicked() {
        actions.push(Action::EditWindow(id));
        ui.close();
    }
    if !bx && !info.editing && ui.add_enabled(info.has_sel, egui::Button::new(tr("선택한 부분 복사")).shortcut_text("Ctrl+C")).clicked() {
        actions.push(Action::CopySel(m.project));
        ui.close();
    }
    if !bx && ui.button(tr("메모 내용 전체 복사")).clicked() {
        actions.push(Action::CopyAll(id));
        ui.close();
    }
    if !bx {
        menu_sep(ui);
    }
    // ---- Add notes
    if !bx && ui.button(tr("└ 하위 메모 추가")).clicked() {
        actions.push(Action::AddChild(id));
        ui.close();
    }
    if ui.button(tr("＋ 같은 단계 메모 추가")).clicked() {
        actions.push(Action::AddSibling(id));
        ui.close();
    }
    if info.has_children && ui.button(if m.collapsed { tr("하위 메모 펼치기") } else { tr("하위 메모 접기") }).clicked() {
        actions.push(Action::ToggleCollapse(id));
        ui.close();
    }
    if ui.button(tr("⇄ 다른 메모판으로 옮기기·복사…")).clicked() {
        actions.push(Action::Transfer(id));
        ui.close();
    }
    menu_sep(ui);
    // ---- Appearance
    if !info.groups.is_empty() {
        menu_caption(ui, tr("그룹"));
        ui.horizontal_wrapped(|ui| {
            ui.add_space(6.0);
            if ui.radio(m.group.is_none(), tr("없음")).clicked() {
                actions.push(Action::SetGroup(id, None));
            }
            for g in &info.groups {
                if ui.radio(m.group == Some(g.id), fit_name(ui, &g.name, 380.0)).clicked() {
                    actions.push(Action::SetGroup(id, Some(g.id)));
                }
            }
        });
    }
    // The capture collection has a fixed background and no text, so no color or font choices
    if !bx {
    menu_caption(ui, if info.has_children { tr("배경색 (하위 메모도 함께)") } else { tr("배경색") });
    match swatches(ui, &BG_COLORS, if m.bg_custom.is_some() { None } else { Some(m.bg_color) }, m.bg_custom, m.bg_custom.map(c).unwrap_or(c(BG_COLORS[m.bg_color.min(BG_COLORS.len() - 1)].1)), true, Id::new(("memomenupick", id))) {
        Some(Pick::Preset(i)) => actions.push(Action::MemoBg(id, i)),
        Some(Pick::Custom(rgb)) => actions.push(Action::MemoBgCustom(id, rgb)),
        None => {}
    }
    menu_caption(ui, tr("글꼴"));
    ui.horizontal_wrapped(|ui| {
        ui.add_space(6.0);
        let cur = m.font;
        let def_name = tr(crate::fonts::FONT_CHOICES[(info.default_font as usize).min(crate::fonts::FONT_CHOICES.len() - 1)].0);
        if ui.add(egui::Button::new(RichText::new(trf("기본: {}", &[&def_name])).small()).selected(cur.is_none())).clicked() {
            actions.push(Action::MemoFont(id, None));
        }
        for (i, (name, _)) in crate::fonts::FONT_CHOICES.iter().enumerate() {
            let b = egui::Button::new(RichText::new(tr(name)).small()).selected(cur == Some(i as u8));
            if ui.add(b).clicked() {
                actions.push(Action::MemoFont(id, Some(i as u8)));
            }
        }
    });
    if ui.checkbox(&mut m.markdown.clone(), tr("마크다운 꾸밈 (# 제목, **굵게**, *기울임*, `코드`)")).clicked() {
        actions.push(Action::MemoMarkdown(id));
    }
    menu_sep(ui);
    }
    // ---- How it is shown
    if m.mode == ViewMode::Full && ui.button(if m.hide_title { tr("▽ 제목줄 늘 보이기") } else { tr("△ 제목줄 감추기") }).clicked() {
        actions.push(Action::MemoToggleTitle(id));
        ui.close();
    }
    if m.docked {
        if ui.button(tr("▔ 제자리로 꺼내기")).clicked() {
            actions.push(Action::MemoDock(id, false));
            ui.close();
        }
    } else if ui.button(tr("▁ 바닥 단추로 접기 (더블클릭하면 제자리로)")).clicked() {
        actions.push(Action::MemoDock(id, true));
        ui.close();
    }
    if m.visible {
        if ui.button(tr("👁 화면에서 숨기기")).clicked() {
            actions.push(Action::SetVisible(id, false));
            ui.close();
        }
    } else if ui.button(tr("👁 화면에 다시 보이기")).clicked() {
        actions.push(Action::SetVisible(id, true));
        ui.close();
    }
    menu_caption(ui, tr("위치 (제목줄을 끌어도 됨)"));
    ui.horizontal(|ui| {
        ui.add_space(2.0);
        if ui.button("▲").on_hover_text(tr("위로")).clicked() {
            actions.push(Action::MoveUp(id));
        }
        if ui.button("▼").on_hover_text(tr("아래로")).clicked() {
            actions.push(Action::MoveDown(id));
        }
        if ui.button("→").on_hover_text(tr("위 메모의 하위로")).clicked() {
            actions.push(Action::Indent(id));
        }
        if ui.button("←").on_hover_text(tr("한 단계 위로")).clicked() {
            actions.push(Action::Outdent(id));
        }
    });
    menu_sep(ui);
    // ---- Attachments, capture, settings
    if !bx && ui.button(tr("📎 파일 첨부…")).clicked() {
        actions.push(Action::AttachPick(id));
        ui.close();
    }
    capture_section(ui, CapTarget::Memo(id), info.has_last_capture, info.capture_delay, actions);
    if bx {
        if ui.button(tr("들어 있는 폴더 열기")).clicked() {
            actions.push(Action::ShowFolder(capture_dir().to_string_lossy().into()));
            ui.close();
        }
        menu_sep(ui);
        // The capture collection itself cannot be deleted (it hides itself when empty). Only its files are deleted
        if ui.add_enabled(!m.attachments.is_empty(), egui::Button::new(RichText::new(tr("✖ 모두 지우기… (파일도 지움)")).color(DARK_RED))).clicked() {
            actions.push(Action::AskClearCaptures(id));
            ui.close();
        }
        return;
    }
    for (i, a) in m.attachments.iter().enumerate() {
        ui.horizontal(|ui| {
            let r = ui.add(egui::Button::new(RichText::new(format!("@{}", a.label)).color(Color32::from_rgb(20, 70, 170)).background_color(Color32::from_rgb(220, 232, 255))).small());
            if r.on_hover_text(trf("{}\n누르면 열기", &[&a.orig_name])).clicked() {
                actions.push(Action::Open(a.path.clone()));
            }
            if ui.small_button(tr("본문에 넣기")).clicked() {
                actions.push(Action::AttInsert(id, i));
            }
            if ui.small_button(tr("삭제")).clicked() {
                actions.push(Action::AttRemove(id, i));
            }
        });
    }
    if ui.button(tr("⚙ 메모 설정…")).clicked() {
        actions.push(Action::MemoSettings(id));
        ui.close();
    }
    menu_sep(ui);
    if ui.button(tr("🗑 휴지통으로")).clicked() {
        actions.push(Action::Trash(id));
        ui.close();
    }
    if ui.button(RichText::new(tr("✖ 완전히 지우기")).color(DARK_RED)).clicked() {
        actions.push(Action::AskPurge(id));
        ui.close();
    }
    if info.editing {
        let n = m.body.chars().count();
        ui.label(RichText::new(trf("글자 수 {} / {}", &[&n, &info.char_limit])).small().color(if n >= info.char_limit { DARK_RED } else { Color32::GRAY }));
    }
}

/// Body view (highlights @references)
/// Returns: (text response, double-clicked character position, clicked checkbox position)
fn body_view(ui: &mut egui::Ui, m: &Memo, actions: Option<&mut Vec<Action>>) -> (egui::Response, Option<(usize, usize)>, Option<usize>) {
    if m.body.is_empty() {
        let r = ui.add(egui::Label::new(RichText::new(tr("(본문 없음)")).weak()).sense(Sense::click()));
        let at = if r.clicked() { Some((0, 0)) } else { None };
        return (r, at, None);
    }
    let labels: Vec<(String, bool)> = m.attachments.iter().map(|a| (a.label.clone(), is_image_path(&a.path))).collect();
    let base = m.base_style();
    let st = richtext::expand(&m.styles, m.body.chars().count(), base);
    let mut job = styled_job(&m.body, &st, base, &labels, text_opt(ui.ctx(), m));
    job.wrap.max_width = ui.available_width();
    // Arabic paragraphs are right-aligned
    job.rtl_fill = true;
    let galley = ui.fonts_mut(|f| {
        hang_indents(&mut job, f);
        f.layout_job(job)
    });
    ui.data_mut(|d| d.insert_temp(Id::new(("bv_galley", m.id)), galley.clone()));
    // Clicking outside the text (right of a line end, below the text) also starts editing at the nearest position
    let top = ui.cursor().min;
    let area_rect = egui::Rect::from_min_size(top, Vec2::new(ui.available_width(), galley.size().y.max(ui.available_height())));
    let area = ui.interact(area_rect, ui.id().with(("body_area", m.id)), Sense::click());
    let r = ui.add(egui::Label::new(galley.clone()).selectable(true));
    let (toggled, img_hit) = paint_overlays(ui, &galley, r.rect.min, &m.body, m, r.id, actions);
    // Character position of the click (editing starts with the cursor there). A double click selects the word
    let pos_at = |r: &egui::Response| r.interact_pointer_pos().map(|p| galley.cursor_from_pos(p - r.rect.min).index.0);
    let at = if toggled.is_some() || img_hit {
        None
    } else if r.double_clicked() {
        pos_at(&r).map(|i| word_at(&m.body, i))
    } else if r.clicked() {
        pos_at(&r).map(|i| (i, i))
    } else if area.clicked() {
        area.interact_pointer_pos().map(|p| galley.cursor_from_pos(p - r.rect.min).index.0).map(|i| (i, i))
    } else {
        None
    };
    (r.union(area), at, toggled)
}

/// (start, end) of the word containing character position at. (at, at) if it is not a word
fn word_at(text: &str, at: usize) -> (usize, usize) {
    let ch: Vec<char> = text.chars().collect();
    let at = at.min(ch.len());
    let w = |c: char| c.is_alphanumeric() || c == '_';
    let mut a = at;
    let mut b = at;
    if !(b < ch.len() && w(ch[b])) && !(a > 0 && w(ch[a - 1])) {
        return (at, at);
    }
    while a > 0 && w(ch[a - 1]) {
        a -= 1;
    }
    while b < ch.len() && w(ch[b]) {
        b += 1;
    }
    (a, b)
}

/// Text layout combining per-character styles and "@name" reference highlighting
/// Whether the current input language is not English (Korean etc.)
/// Windows: ask the IME for its conversion state. Elsewhere: guess from whether recent input was IME composition
/// Whether CapsLock is on (Windows: GetKeyState, Linux X11: Lock bit of the keyboard state)
fn caps_lock_on() -> bool {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyState(0x14) & 1 != 0
    }
    #[cfg(not(windows))]
    imelang::x_keyboard().map(|k| k.0).unwrap_or(false)
}

/// Input language when editing starts. want = language guessed from the character next to the cursor
fn ime_sym_at_start(ctx: &egui::Context, want: &'static str) -> &'static str {
    #[cfg(not(windows))]
    if let Some((_, layout, variant)) = imelang::x_keyboard() {
        // Unless the script is typed through an IME, follow the keyboard (clicking next to Russian text on an English layout must not show Я)
        if imelang::xkb_sym(&layout, &variant).is_none() && !layout.is_empty() && !["ㄱ", "あ", "ア", "中", "Ư"].contains(&want) {
            return ime_sym_now(ctx, "A");
        }
    }
    ime_sym_now(ctx, want)
}

fn ime_sym_now(ctx: &egui::Context, prev: &'static str) -> &'static str {
    #[cfg(windows)]
    {
        let _ = (ctx, prev);
        use windows_sys::Win32::UI::Input::Ime::ImmGetDefaultIMEWnd;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SendMessageW};
        unsafe {
            // Language of the keyboard layout + conversion state of the IME (IME_CMODE_NATIVE)
            let lang = (GetKeyboardLayout(0) as usize & 0xffff) as u16;
            let fg = GetForegroundWindow();
            let ime = if fg.is_null() { std::ptr::null_mut() } else { ImmGetDefaultIMEWnd(fg) };
            // WM_IME_CONTROL(0x283) + IMC_GETCONVERSIONMODE(1) / IMC_GETOPENSTATUS(5).
            // Japanese and Chinese IMEs switch to Latin by turning the IME on/off (open status), so check that too
            let (open, mode) = if ime.is_null() { (false, 0) } else { (SendMessageW(ime, 0x283, 5, 0) != 0, SendMessageW(ime, 0x283, 1, 0) as u32) };
            imelang::lang_sym(lang, open, mode)
        }
    }
    #[cfg(not(windows))]
    {
        // Linux: if the keyboard layout belongs to the language, use it as is (German, Russian, Arabic ...)
        let mut v = prev;
        if let Some((_, layout, variant)) = imelang::x_keyboard() {
            if let Some(s) = imelang::xkb_sym(&layout, &variant) {
                return s;
            }
            // Back from another layout to the English one (scripts typed through an IME are guessed below)
            if !layout.is_empty() && !["ㄱ", "あ", "ア", "中", "Ư"].contains(&prev) {
                v = "A";
            }
        }
        // English layout + IME (Korean, Japanese, Chinese, Vietnamese): guess from the composed/entered characters
        let start = v;
        ctx.input(|i| {
            for e in &i.events {
                let (t, ime) = match e {
                    egui::Event::Ime(egui::ImeEvent::Preedit { text, .. }) => (text.as_str(), true),
                    egui::Event::Ime(egui::ImeEvent::Commit(t)) => (t.as_str(), true),
                    egui::Event::Text(t) => (t.as_str(), false),
                    _ => ("", false),
                };
                if let Some(s) = t.chars().rev().find_map(imelang::script_sym) {
                    v = match s {
                        // Only Han characters: treat as あ if Japanese was in use or the UI is Japanese
                        "中" if start == "あ" || start == "ア" || crate::i18n::lang() == crate::i18n::Lang::Ja => "あ",
                        // Vietnamese IMEs usually compose Latin letters too
                        "A" if ime && v == "Ư" => v,
                        s => s,
                    };
                }
            }
        });
        v
    }
}

/// Switch the IME to the state that types this script (sym): "A" = Latin, otherwise the native script.
/// Only if the current keyboard layout is of that language (e.g. no switch to Hangul when clicking next to Japanese text on a Korean layout). Windows only
fn ime_set_native(sym: &'static str) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Input::Ime::ImmGetDefaultIMEWnd;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SendMessageW};
        let prim = (GetKeyboardLayout(0) as usize & 0x3ff) as u16;
        let native = sym != "A";
        let fits = match sym {
            "A" => true,
            "ㄱ" => prim == 0x12,
            "あ" | "ア" => prim == 0x11,
            // Han characters: both Japanese and Chinese
            "中" => prim == 0x04 || prim == 0x11,
            _ => false,
        };
        if !fits {
            return;
        }
        let fg = GetForegroundWindow();
        if fg.is_null() {
            return;
        }
        let ime = ImmGetDefaultIMEWnd(fg);
        if ime.is_null() {
            return;
        }
        // WM_IME_CONTROL(0x283): IMC_GETCONVERSIONMODE(1) / IMC_SETCONVERSIONMODE(2) / IMC_GETOPENSTATUS(5) / IMC_SETOPENSTATUS(6)
        if prim == 0x11 || prim == 0x04 {
            // Japanese/Chinese: toggled by turning the IME on/off
            let open = SendMessageW(ime, 0x283, 5, 0) != 0;
            if open != native {
                SendMessageW(ime, 0x283, 6, native as isize);
            }
            if !native {
                return;
            }
        }
        let mode = SendMessageW(ime, 0x283, 1, 0) as usize;
        let new = if native { mode | 1 } else { mode & !1 };
        if new != mode {
            SendMessageW(ime, 0x283, 2, new as isize);
        }
    }
    #[cfg(not(windows))]
    let _ = sym;
}

/// Prefix of a list line: (number of indent spaces, marker length (bullet or checkbox 1, number "12." 3)). None if not a list
fn list_prefix(cs: &[char]) -> Option<(usize, usize)> {
    let n = cs.iter().take_while(|c| **c == ' ').count();
    if n < cs.len() && (listedit::BULLETS.contains(&cs[n]) || listedit::is_todo(cs[n])) && cs.get(n + 1) == Some(&' ') {
        return Some((n, 1));
    }
    let d = cs[n..].iter().take_while(|c| c.is_ascii_digit()).count();
    if d > 0 && cs.get(n + d) == Some(&'.') && cs.get(n + d + 1) == Some(&' ') {
        return Some((n, d + 1));
    }
    None
}

/// List indentation: the same width per level (relative to the font size) and the same bullet cell width.
/// The text starts at a consistent position per level even if bullet widths differ between fonts.
/// Long items wrap aligned with their first character (hanging indent)
const LIST_STEP: f32 = 1.3; // Width of one level (multiple of the font size)
const LIST_BOX: f32 = 1.25; // Bullet cell width

fn hang_indents(job: &mut LayoutJob, f: &mut egui::epaint::text::FontsView<'_>) {
    let text = job.text.clone();
    let ns = job.sections.len();
    let mut si = 0;
    while si < ns {
        let st = job.sections[si].byte_range.start.0;
        if st != 0 && !text[..st].ends_with('\n') {
            si += 1;
            continue;
        }
        let line = text[st..].split('\n').next().unwrap_or("");
        let cs: Vec<char> = line.chars().collect();
        // Shift+Enter continuation line: indented to where the item text starts (no actual spaces)
        if cs.first() == Some(&listedit::CONT) {
            let prefix = listedit::cont_prefix(&text[..st]);
            let pc: Vec<char> = prefix.chars().collect();
            if let Some((n, ml)) = list_prefix(&pc) {
                let font = job.sections.get(si + 1).unwrap_or(&job.sections[si]).format.font_id.clone();
                let em = font.size;
                let marker: String = pc[n..n + ml].iter().collect();
                let wm = f.layout_no_wrap(marker, font, Color32::BLACK).size().x;
                let w = (n / listedit::INDENT) as f32 * LIST_STEP * em + (LIST_BOX * em).max(wm + 0.35 * em);
                job.sections[si].leading_space = w;
                job.sections[si].wrap_indent = w;
            }
            si += 1;
            continue;
        }
        let Some((n, ml)) = list_prefix(&cs) else {
            si += 1;
            continue;
        };
        if n + ml + 1 >= cs.len() + 1 {
            si += 1;
            continue;
        }
        // Section order (as split by styled_job): [indent spaces] marker, following space
        let mi = if n > 0 { si + 1 } else { si };
        let ai = mi + 1;
        if ai >= ns {
            break;
        }
        let font = job.sections[mi].format.font_id.clone();
        let em = font.size;
        let marker: String = cs[n..n + ml].iter().collect();
        let wm = f.layout_no_wrap(marker, font, Color32::BLACK).size().x;
        let lead = (n / listedit::INDENT) as f32 * LIST_STEP * em;
        let bx = (LIST_BOX * em).max(wm + 0.35 * em);
        // Actual width of the indent spaces (tiny glyphs) and the following space is almost 0
        let tiny = |i: usize, f: &mut egui::epaint::text::FontsView<'_>, job: &LayoutJob| {
            let r = job.sections[i].byte_range.start.0..job.sections[i].byte_range.end.0;
            f.layout_no_wrap(text[r].to_string(), job.sections[i].format.font_id.clone(), Color32::BLACK).size().x
        };
        let t_sp = if n > 0 { tiny(si, f, job) } else { 0.0 };
        let t_after = tiny(ai, f, job);
        job.sections[si].leading_space = lead;
        job.sections[ai].leading_space = (bx - wm).max(0.0);
        job.sections[si].wrap_indent = lead + t_sp + bx + t_after;
        si = ai + 1;
    }
}

/// Special spots in the body: (start, end, kind, attachment name)
/// Kind 1 = @reference (existing attachment), 2 = @reference (missing), 3 = small image ![imgN], 4 = to-do checkbox character
fn body_tokens(chars: &[char], labels: &[(String, bool)]) -> Vec<(usize, usize, u8, String)> {
    let mut out = vec![];
    let mut i = 0;
    let mut line_start = true;
    while i < chars.len() {
        let c = chars[i];
        if line_start {
            // Checkbox at the line start (after the indent)
            let mut k = i;
            while k < chars.len() && chars[k] == ' ' {
                k += 1;
            }
            if k + 1 < chars.len() && listedit::is_todo(chars[k]) && chars[k + 1] == ' ' {
                out.push((k, k + 1, 4, String::new()));
            }
            line_start = false;
        }
        if c == '\n' {
            line_start = true;
            i += 1;
            continue;
        }
        if c == '!' && chars.get(i + 1) == Some(&'[') {
            if let Some(off) = chars[i + 2..].iter().take(40).position(|x| *x == ']' || *x == '\n') {
                let j = i + 2 + off;
                if chars[j] == ']' {
                    let name: String = chars[i + 2..j].iter().collect();
                    if labels.iter().any(|l| l.0 == name && l.1) {
                        out.push((i, j + 1, 3, name));
                        i = j + 1;
                        continue;
                    }
                }
            }
        }
        if c == '@' {
            let mut j = i + 1;
            while j < chars.len() && !(chars[j].is_whitespace() || ",.;:!?()[]{}<>\"'@".contains(chars[j])) {
                j += 1;
            }
            if j > i + 1 {
                let name: String = chars[i + 1..j].iter().collect();
                // Highlight as a reference only if it is actually attached (unknown names are plain text)
                if labels.iter().any(|l| l.0 == name) {
                    out.push((i, j, 1, name));
                    i = j;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

/// Toggle bold/italic: off if all selected characters have it, otherwise on. Without a selection, for characters typed next
fn toggle_flag(styles: &mut [St], pending: &mut Option<(St, usize)>, a: usize, b: usize, fl: u8, base: St) {
    if a < b {
        let b = b.min(styles.len());
        let all = styles[a.min(b)..b].iter().all(|s| s.2 & fl != 0);
        for s in styles.iter_mut().take(b).skip(a) {
            s.2 = if all { s.2 & !fl } else { s.2 | fl };
        }
    } else {
        let now = pending.filter(|p| p.1 == a).map(|p| p.0).unwrap_or_else(|| if a > 0 { styles.get(a - 1).copied().unwrap_or(base) } else { styles.first().copied().unwrap_or(base) });
        *pending = Some(((now.0, now.1, now.2 ^ fl), a));
    }
}

/// Setting: Shift+Enter in a list also starts a new item
static SHIFT_ENTER_ITEM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Default font from the settings (when the note does not set one)
static DEFAULT_FONT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

fn text_opt(ctx: &egui::Context, m: &Memo) -> TextOpt {
    let font = m.font.unwrap_or_else(|| DEFAULT_FONT.load(std::sync::atomic::Ordering::Relaxed));
    crate::fonts::ensure(ctx, font);
    if m.markdown {
        crate::fonts::ensure(ctx, 1);
    }
    TextOpt { font, md: m.markdown }
}

/// Body drawing options: font index, Markdown styling
#[derive(Clone, Copy, Default, PartialEq)]
struct TextOpt {
    font: u8,
    md: bool,
}

// Markdown styling flags (per character)
const MD_BOLD: u8 = 1;
const MD_ITALIC: u8 = 2;
const MD_CODE: u8 = 4;
const MD_STRIKE: u8 = 8;
const MD_DIM: u8 = 16;
const MD_QUOTE: u8 = 32;
const MD_LINK: u8 = 64;

/// Markdown: per character (styling, heading level). Markers are dimmed, not removed (positions stay the same, so editing and styles are safe)
fn md_marks(chars: &[char]) -> (Vec<u8>, Vec<u8>) {
    let n = chars.len();
    let mut md = vec![0u8; n];
    let mut hd = vec![0u8; n];
    let mut in_fence = false;
    let mut s = 0;
    while s <= n {
        let e = chars[s..].iter().position(|c| *c == '\n').map(|k| s + k).unwrap_or(n);
        let line = &chars[s..e];
        let ind = line.iter().take_while(|c| **c == ' ' || **c == listedit::CONT).count();
        let body = &line[ind..];
        if body.len() >= 3 && body[..3] == ['`', '`', '`'] {
            in_fence = !in_fence;
            for x in md.iter_mut().take(e).skip(s) {
                *x |= MD_CODE | MD_DIM;
            }
        } else if in_fence {
            for x in md.iter_mut().take(e).skip(s) {
                *x |= MD_CODE;
            }
        } else {
            // # Heading
            let h = body.iter().take_while(|c| **c == '#').count();
            if ind == 0 && (1..=6).contains(&h) && body.get(h) == Some(&' ') {
                for x in hd.iter_mut().take(e).skip(s) {
                    *x = h as u8;
                }
                for x in md.iter_mut().take(s + h + 1).skip(s) {
                    *x |= MD_DIM;
                }
            }
            // > Quote
            if body.first() == Some(&'>') {
                for x in md.iter_mut().take(e).skip(s + ind) {
                    *x |= MD_QUOTE;
                }
                md[s + ind] |= MD_DIM;
            }
            md_inline(chars, s + ind, e, &mut md);
        }
        s = e + 1;
    }
    (md, hd)
}

fn md_inline(ch: &[char], s: usize, e: usize, md: &mut [u8]) {
    // `code` first: no other styling inside it
    let mut i = s;
    while i < e {
        if ch[i] == '`' {
            if let Some(k) = (i + 1..e).find(|&k| ch[k] == '`') {
                if k > i + 1 {
                    for x in md.iter_mut().take(k + 1).skip(i) {
                        *x |= MD_CODE;
                    }
                    md[i] |= MD_DIM;
                    md[k] |= MD_DIM;
                    i = k + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    let free = |md: &[u8], a: usize, b: usize| md[a..b].iter().all(|x| x & MD_CODE == 0);
    let word = |c: Option<&char>| c.map(|c| c.is_alphanumeric()).unwrap_or(false);
    // **bold** __bold__ ~~strikethrough~~
    for (d, flag) in [("**", MD_BOLD), ("__", MD_BOLD), ("~~", MD_STRIKE)] {
        let d: Vec<char> = d.chars().collect();
        let mut i = s;
        while i + 1 < e {
            if ch[i..i + 2] == d[..] && i + 2 < e && ch[i + 2] != ' ' && free(md, i, i + 2) && !(d[0] == '_' && i > 0 && word(ch.get(i - 1))) {
                if let Some(k) = (i + 3..e.saturating_sub(1)).find(|&k| ch[k..k + 2] == d[..] && ch[k - 1] != ' ' && free(md, k, k + 2)) {
                    for x in md.iter_mut().take(k + 2).skip(i) {
                        *x |= flag;
                    }
                    for x in [i, i + 1, k, k + 1] {
                        md[x] |= MD_DIM;
                    }
                    i = k + 2;
                    continue;
                }
            }
            i += 1;
        }
    }
    // *italic* _italic_ (excluding asterisks already used by **)
    for d in ['*', '_'] {
        let mut i = s;
        while i < e {
            let open = ch[i] == d && md[i] & MD_DIM == 0 && i + 1 < e && ch[i + 1] != ' ' && ch[i + 1] != d && free(md, i, i + 1) && !(d == '_' && i > 0 && word(ch.get(i - 1)));
            if open {
                if let Some(k) = (i + 2..e).find(|&k| ch[k] == d && md[k] & MD_DIM == 0 && ch[k - 1] != ' ' && free(md, k, k + 1) && !(d == '_' && word(ch.get(k + 1)))) {
                    for x in md.iter_mut().take(k + 1).skip(i) {
                        *x |= MD_ITALIC;
                    }
                    md[i] |= MD_DIM;
                    md[k] |= MD_DIM;
                    i = k + 1;
                    continue;
                }
            }
            i += 1;
        }
    }
    // [text](address)
    let mut i = s;
    while i < e {
        if ch[i] == '[' && free(md, i, i + 1) && !(i > 0 && ch[i - 1] == '!') {
            if let Some(k) = (i + 1..e).find(|&k| ch[k] == ']') {
                if ch.get(k + 1) == Some(&'(') {
                    if let Some(j) = (k + 2..e).find(|&j| ch[j] == ')') {
                        for x in md.iter_mut().take(k).skip(i + 1) {
                            *x |= MD_LINK;
                        }
                        md[i] |= MD_DIM;
                        for x in md.iter_mut().take(j + 1).skip(k) {
                            *x |= MD_DIM;
                        }
                        i = j + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
}

fn styled_job(text: &str, st: &[St], base: St, labels: &[(String, bool)], opt: TextOpt) -> LayoutJob {
    // Per character: 0 plain, 1 reference (exists), 2 reference (missing), 3 small image, 4 checkbox, 5 completed to-do (strikethrough),
    // 6 continuation mark, 7 list indent space, 8 bullet/number, 9 space after the bullet (hang_indents sets the width of 7-9)
    let chars: Vec<char> = text.chars().collect();
    let mut kind = vec![0u8; chars.len()];
    let mut ls = 0;
    while ls <= chars.len() {
        let le = chars[ls..].iter().position(|c| *c == '\n').map(|k| ls + k).unwrap_or(chars.len());
        if let Some((n, ml)) = list_prefix(&chars[ls..le]) {
            for x in kind.iter_mut().take(ls + n).skip(ls) {
                *x = 7;
            }
            for x in kind.iter_mut().take(ls + n + ml).skip(ls + n) {
                *x = 8;
            }
            kind[ls + n + ml] = 9;
        }
        ls = le + 1;
    }
    for (i, ch) in chars.iter().enumerate() {
        if *ch == listedit::CONT {
            kind[i] = 6;
        }
    }
    for (a, b, k, _) in body_tokens(&chars, labels) {
        for x in kind.iter_mut().take(b).skip(a) {
            *x = k;
        }
        if k == 4 && chars[a] == listedit::TODO_DONE {
            // Completed to-do: strike through the rest of the item
            let mut j = a + 2;
            while j < chars.len() && chars[j] != '\n' {
                if kind[j] == 0 {
                    kind[j] = 5;
                }
                j += 1;
            }
        }
    }
    let (md, hd) = if opt.md { md_marks(&chars) } else { (vec![0u8; chars.len()], vec![0u8; chars.len()]) };
    let mut job = LayoutJob::default();
    let mut seg = String::new();
    type Key = (St, u8, u8, u8);
    let mut cur: Option<Key> = None;
    let flush = |job: &mut LayoutJob, seg: &mut String, key: Key| {
        if seg.is_empty() {
            return;
        }
        let ((ci, si, fl), k, mk, h) = key;
        let mut size = FONT_SIZES[(si as usize).min(FONT_SIZES.len() - 1)].1;
        if h > 0 {
            size *= [1.0, 1.6, 1.4, 1.22, 1.1, 1.05, 1.0][h as usize];
        }
        let bold = fl & richtext::BOLD != 0 || mk & MD_BOLD != 0 || h > 0;
        let mut fam = crate::fonts::family(opt.font, bold);
        if mk & MD_CODE != 0 {
            fam = crate::fonts::family(1, false);
        }
        let mut f = TextFormat { font_id: FontId::new(size, fam.clone()), color: c(TEXT_COLORS[(ci as usize).min(TEXT_COLORS.len() - 1)].1), ..Default::default() };
        f.italics = fl & richtext::ITALIC != 0 || mk & MD_ITALIC != 0;
        if mk & MD_QUOTE != 0 {
            f.color = Color32::from_rgb(85, 100, 125);
            f.italics = true;
        }
        if mk & MD_CODE != 0 {
            f.background = Color32::from_black_alpha(18);
            f.color = Color32::from_rgb(150, 40, 70);
        }
        if mk & MD_STRIKE != 0 {
            f.strikethrough = Stroke::new(1.0, f.color);
        }
        if mk & MD_LINK != 0 {
            f.color = Color32::from_rgb(25, 95, 215);
            f.underline = Stroke::new(1.0, Color32::from_rgb(25, 95, 215));
        }
        if mk & MD_DIM != 0 {
            f.color = Color32::from_gray(165);
            f.italics = false;
            f.font_id = FontId::new(size, crate::fonts::family(opt.font, false));
            if mk & MD_CODE != 0 {
                f.font_id = FontId::new(size, crate::fonts::family(1, false));
            }
        }
        if k == 1 {
            // Attachment reference: blue + underline (hover shows the image or file info)
            f.color = Color32::from_rgb(25, 95, 215);
            f.underline = Stroke::new(1.0, Color32::from_rgb(25, 95, 215));
        } else if k == 6 || k == 7 || k == 9 {
            // Continuation marks and spaces before a list: almost zero width (hang_indents positions them)
            // Line height like normal text (so a new Shift+Enter line is visible even when empty)
            f.line_height = Some(size * 1.45);
            f.font_id = FontId::new(1.0, fam);
            f.color = Color32::TRANSPARENT;
            f.background = Color32::TRANSPARENT;
        } else if k == 4 {
            // Hide the checkbox character and draw a box there (paint_overlays)
            f.color = Color32::TRANSPARENT;
        } else if k == 5 {
            f.color = Color32::from_gray(140);
            f.strikethrough = Stroke::new(1.0, Color32::from_gray(120));
        } else if k == 2 {
            f.color = Color32::from_rgb(150, 90, 0);
            f.background = Color32::from_rgb(255, 238, 200);
        } else if k == 3 {
            // Hidden and narrow: a small image is drawn there (paint_thumbs)
            f.font_id = FontId::new(9.0, fam);
            f.extra_letter_spacing = -2.0;
            f.color = Color32::TRANSPARENT;
            f.line_height = Some(18.0);
            f.valign = egui::Align::Center;
        }
        // append() merges equal formats, so push directly (paragraphs must stay separate to set their indentation)
        let start = job.text.len();
        job.text.push_str(seg);
        job.sections.push(egui::text::LayoutSection::new(egui::text::ByteIndex(start)..egui::text::ByteIndex(job.text.len()), f));
        seg.clear();
    };
    for (idx, ch) in chars.iter().enumerate() {
        let k = kind[idx];
        // Keep spaces before and after the list marker as single chunks regardless of style (so hang_indents knows the section order)
        let sty = if k == 7 || k == 9 { base } else { st.get(idx).copied().unwrap_or(base) };
        let (m, h) = if k == 7 || k == 9 { (0, 0) } else { (md[idx], hd[idx]) };
        let key = (sty, k, m, h);
        let para_start = idx > 0 && chars[idx - 1] == '\n';
        let same_marker = k == 8 && cur.map(|c| c.1 == 8).unwrap_or(false) && !para_start;
        if (cur != Some(key) && !same_marker) || para_start {
            if let Some(k) = cur {
                flush(&mut job, &mut seg, k);
            }
            cur = Some(key);
        }
        seg.push(*ch);
    }
    if let Some(k) = cur {
        flush(&mut job, &mut seg, k);
    }
    job
}

/// Pin: not pinned = gray outline lying at an angle, pinned = black and upright
/// Text/line color when hovering board title bar buttons (the button background stays)
const HOVER_INK: Color32 = Color32::from_rgb(30, 110, 235);

/// Text button without a background: only the text color changes on hover
fn glyph_button(ui: &mut egui::Ui, text: &str, size: f32, col: Color32, hot: Color32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(size), Color32::PLACEHOLDER);
    let resp = ui.add(egui::Button::new(RichText::new(text).size(size).color(Color32::TRANSPARENT)).frame(false));
    let pos = resp.rect.center() - galley.size() / 2.0;
    ui.painter().galley_with_override_text_color(pos, galley, if resp.hovered() { hot } else { col });
    resp
}

/// Tooltip for board title bar buttons: placed so it never covers the button.
/// Tooltips cannot leave the window, so below the button if there is room,
/// otherwise (folded board etc.) on one line at the wider side of the button (overflow → …)
fn header_tip(resp: &egui::Response, text: &str) {
    const GAP: f32 = 4.0;
    const PAD: f32 = 5.0; // Tooltip padding + border
    let ctx = &resp.ctx;
    let win = ctx.content_rect();
    let font = FontId::proportional(11.5);
    let wrap = (win.width() - 2.0 * PAD - 4.0).clamp(40.0, 260.0);
    let mut tip = egui::Tooltip::for_enabled(resp);
    if !tip.popup.is_open() {
        return;
    }
    let size = ctx.fonts_mut(|f| f.layout(text.to_owned(), font.clone(), Color32::BLACK, wrap).size());
    let below = resp.rect.bottom() + GAP + size.y + 2.0 * PAD <= win.bottom();
    let (right, left) = (win.right() - resp.rect.right(), resp.rect.left() - win.left());
    let (align, width) = if below {
        (egui::RectAlign::BOTTOM_START, wrap)
    } else {
        let room = right.max(left) - GAP - 2.0 * PAD - 2.0;
        (if right >= left { egui::RectAlign::RIGHT } else { egui::RectAlign::LEFT }, room.max(10.0))
    };
    let style = ctx.global_style();
    let frame = egui::Frame::popup(&style).inner_margin(egui::Margin::symmetric(4, 3)).shadow(egui::Shadow::NONE);
    tip.popup = tip.popup.align(align).align_alternatives(&[]).gap(GAP).width(width).frame(frame);
    tip.show(|ui| {
        ui.set_max_width(width);
        let label = egui::Label::new(RichText::new(text).font(font));
        ui.add(if below { label.wrap() } else { label.truncate() });
    });
}

fn paint_pin(painter: &egui::Painter, rect: egui::Rect, pinned: bool, hover: bool) {
    let c = rect.center();
    let (ang, col) = if pinned { (0.0f32, Color32::from_gray(15)) } else { (0.75f32, Color32::from_gray(150)) };
    let col = if hover { HOVER_INK } else { col };
    let (sn, cs) = ang.sin_cos();
    // Pin shape coordinates (relative to the center, head up)
    let rot = |x: f32, y: f32| c + egui::vec2(x * cs - y * sn, x * sn + y * cs);
    let head = rot(0.0, -5.5);
    let body = [rot(-2.3, -3.0), rot(2.3, -3.0), rot(3.0, 1.5), rot(-3.0, 1.5)];
    let flange = [rot(-5.0, 2.0), rot(5.0, 2.0)];
    let needle = [rot(0.0, 2.0), rot(0.0, if pinned { 7.5 } else { 8.5 })];
    let st = Stroke::new(1.3, col);
    if pinned {
        painter.circle_filled(head, 3.2, col);
        painter.add(egui::Shape::convex_polygon(body.to_vec(), col, Stroke::NONE));
        painter.line_segment(flange, Stroke::new(2.0, col));
        painter.line_segment(needle, Stroke::new(1.4, col));
        // Shadow where it is stuck in
        painter.circle_filled(needle[1] + egui::vec2(0.0, 0.5), 1.4, col.gamma_multiply(0.35));
    } else {
        painter.circle_stroke(head, 3.0, st);
        painter.add(egui::Shape::closed_line(body.to_vec(), st));
        painter.line_segment(flange, st);
        painter.line_segment(needle, Stroke::new(1.1, col));
    }
}

fn attachment_chips(ui: &mut egui::Ui, m: &Memo, actions: &mut Vec<Action>) {
    if m.attachments.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (i, a) in m.attachments.iter().enumerate() {
            let icon = if a.linked { "🔗" } else { "📎" };
            let r = ui.add(egui::Button::new(RichText::new(format!("{icon}@{}", a.label)).small().color(Color32::from_rgb(20, 70, 170)).background_color(Color32::from_rgb(220, 232, 255))).small());
            let tip = if a.linked { trf("{}\n(연결: {})\n누르면 열기 · 우클릭 메뉴", &[&a.orig_name, &a.path]) } else { trf("{}\n누르면 열기 · 우클릭 메뉴", &[&a.orig_name]) };
            // Tooltip with the image if it is one, otherwise the file info
            let r = r.on_hover_ui(|ui| {
                attachment_info(ui, a);
                ui.label(RichText::new(tip).small().weak());
            });
            if r.clicked() {
                actions.push(Action::Open(a.path.clone()));
            }
            r.context_menu(|ui| att_menu(ui, m, i, actions));
        }
    });
}

/// Content of the capture collection: thumbnails without text, left to right, wrapping when a row is full
fn capture_tiles(ui: &mut egui::Ui, m: &Memo, actions: &mut Vec<Action>) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(5.0);
        for (i, a) in m.attachments.iter().enumerate() {
            let r = capbox::tile(ui, a, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let broken = matches!(capbox::thumb(ui.ctx(), &a.path), capbox::Thumb::Broken);
            // Single click = show the folder in the file manager, double click = open the file.
            // Wait (about 0.35 s) to be sure there is no second click, so a double click does not open the file manager
            let click_id = Id::new(("cap_click", m.id));
            let now = ui.input(|i| i.time);
            if r.double_clicked() {
                ui.data_mut(|d| d.remove::<(f64, String)>(click_id));
                if !broken {
                    actions.push(Action::Open(a.path.clone()));
                }
            } else if r.clicked() && !r.triple_clicked() {
                ui.data_mut(|d| d.insert_temp(click_id, (now, a.path.clone())));
            }
            if let Some((t0, _)) = ui.data(|d| d.get_temp::<(f64, String)>(click_id)).filter(|(_, p)| *p == a.path) {
                let wait = ui.ctx().options(|o| o.input_options.max_double_click_delay) + 0.05;
                if now - t0 >= wait {
                    ui.data_mut(|d| d.remove::<(f64, String)>(click_id));
                    if now - t0 < 2.0 {
                        // If the file is broken and even the old folder is gone, use the current capture folder
                        let here = std::path::Path::new(&a.path).parent().map(|d| d.is_dir()).unwrap_or(false);
                        actions.push(Action::ShowFolder(if here { a.path.clone() } else { capture_dir().to_string_lossy().into() }));
                    }
                } else {
                    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64((wait - (now - t0)).max(0.01)));
                }
            }
            r.context_menu(|ui| att_menu(ui, m, i, actions));
            r.on_hover_ui(|ui| {
                if broken {
                    ui.label(RichText::new(&a.orig_name).strong());
                    ui.label(tr("파일이 지워졌거나 옮겨졌습니다."));
                    ui.label(RichText::new(&a.path).small().weak());
                } else {
                    attachment_info(ui, a);
                    ui.label(RichText::new(tr("누르면 폴더 열기 · 더블클릭하면 파일 열기 · 우클릭 메뉴")).small().weak());
                }
            });
        }
    });
}

/// Context menu of one attachment (shared by the attachment list below and images in the body)
fn att_menu(ui: &mut egui::Ui, m: &Memo, i: usize, actions: &mut Vec<Action>) {
    let Some(a) = m.attachments.get(i) else { return };
    if ui.button(tr("📋 복사하기")).clicked() {
        actions.push(Action::AttCopy(m.id, i));
        ui.close();
    }
    if ui.button(tr("열기")).clicked() {
        actions.push(Action::Open(a.path.clone()));
        ui.close();
    }
    if ui.button(tr("들어 있는 폴더 열기")).clicked() {
        actions.push(Action::ShowFolder(a.path.clone()));
        ui.close();
    }
    if !m.capture_box && ui.button(trf("본문 끝에 @{} 넣기", &[&a.label])).clicked() {
        actions.push(Action::AttInsert(m.id, i));
        ui.close();
    }
    ui.separator();
    let del = if a.linked { tr("🗑 연결 빼기… (원래 파일은 둠)") } else { tr("🗑 첨부 지우기… (파일도 지움)") };
    if ui.button(RichText::new(del).color(DARK_RED)).clicked() {
        actions.push(Action::AttRemove(m.id, i));
        ui.close();
    }
}

/// Keeps the clipboard alive while the app runs (on Linux the content disappears with its owner)
fn with_clipboard<R>(f: impl FnOnce(&mut arboard::Clipboard) -> R) -> Option<R> {
    static CB: std::sync::Mutex<Option<arboard::Clipboard>> = std::sync::Mutex::new(None);
    let mut g = CB.lock().ok()?;
    if g.is_none() {
        *g = arboard::Clipboard::new().ok();
    }
    g.as_mut().map(f)
}

/// Note text → clipboard. With lists, HTML goes along with the plain text,
/// so rich text boxes (Claude, ChatGPT, mail, Word) receive real bullets and numbers
fn clip_text(raw: &str) -> bool {
    let plain = listedit::to_plain(raw);
    with_clipboard(|cb| {
        let rich = listedit::has_list(raw) && cb.set_html(listedit::to_html(raw), Some(plain.clone())).is_ok();
        rich || cb.set_text(plain).is_ok()
    })
    .unwrap_or(false)
}

/// Image → clipboard (to paste into other apps)
fn clip_copy_image(img: &image::RgbaImage) -> bool {
    with_clipboard(|cb| cb.set_image(arboard::ImageData { width: img.width() as usize, height: img.height() as usize, bytes: img.as_raw().clone().into() }).is_ok()).unwrap_or(false)
}

/// One attachment to the clipboard: images as images, other files as files (Windows) or paths (elsewhere)
fn clip_copy_attachment(path: &str) -> bool {
    if is_image_path(path) {
        #[cfg(windows)]
        {
            return crate::winclip::set_rich("", "", &[path.to_string()]);
        }
        #[cfg(not(windows))]
        {
            return image::open(path).map(|im| clip_copy_image(&im.to_rgba8())).unwrap_or(false);
        }
    }
    #[cfg(windows)]
    {
        crate::winclip::set_files(&[path.to_string()])
    }
    #[cfg(not(windows))]
    {
        with_clipboard(|cb| cb.set_text(path.to_string()).is_ok()).unwrap_or(false)
    }
}

fn attach_file(m: &mut Memo, src: &std::path::Path) -> Result<String, String> {
    if !src.is_file() {
        return Err(trf("파일이 없습니다: {}", &[&src.display()]));
    }
    let orig = src.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string();
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let is_img = ["png", "jpg", "jpeg", "gif", "bmp", "webp", "svg"].contains(&ext.as_str());
    let prefix = if is_img { "img" } else { "file" };
    let n = m
        .attachments
        .iter()
        .filter_map(|a| a.label.strip_prefix(prefix).and_then(|x| x.parse::<u32>().ok()))
        .max()
        .unwrap_or(0)
        + 1;
    let label = format!("{prefix}{n}");
    let dir = if m.capture_box { capture_dir() } else { data_dir().join("attachments").join(m.id.to_string()) };
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dest = dir.join(format!("{label}_{orig}"));
    std::fs::copy(src, &dest).map_err(|e| e.to_string())?;
    forget_image(&dest.to_string_lossy());
    m.attachments.push(Attachment { label: label.clone(), path: dest.to_string_lossy().into(), orig_name: orig, linked: false });
    Ok(label)
}

/// Take the files dropped on this window (cleared so they are handled only once)
fn take_dropped(ctx: &egui::Context) -> Vec<std::path::PathBuf> {
    ctx.input_mut(|i| {
        let v: Vec<std::path::PathBuf> = i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect();
        i.raw.dropped_files.clear();
        v
    })
}

/// Dropped files: point to the original location without copying
fn attach_link(m: &mut Memo, src: &std::path::Path) -> Result<String, String> {
    if !src.exists() {
        return Err(trf("파일이 없습니다: {}", &[&src.display()]));
    }
    let orig = src.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string();
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let is_img = src.is_file() && ["png", "jpg", "jpeg", "gif", "bmp", "webp"].contains(&ext.as_str());
    let prefix = if is_img { "img" } else { "file" };
    let n = m.attachments.iter().filter_map(|a| a.label.strip_prefix(prefix).and_then(|x| x.parse::<u32>().ok())).max().unwrap_or(0) + 1;
    let label = format!("{prefix}{n}");
    m.attachments.push(Attachment { label: label.clone(), path: src.to_string_lossy().into(), orig_name: orig, linked: true });
    Ok(label)
}

fn open_path(path: &str) {
    #[cfg(windows)]
    let r = std::process::Command::new("explorer").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(path).spawn();
    let _ = r;
}

/// Text selection state shared between painting and the input filter (plugin)
#[derive(Default)]
struct SelShared {
    /// The last finished text selection
    last: Option<String>,
    /// Body (text view) areas of each window (from the previous frame)
    bodies: Vec<(egui::ViewportId, egui::Rect)>,
    /// Position of an intercepted right click
    ctx_click: Option<(egui::ViewportId, egui::Pos2)>,
    /// Window whose matching button release must be dropped as well
    swallow_up: Vec<egui::ViewportId>,
    /// Copied text containing images (![imgN]) (original text). Written again to the clipboard with images next frame
    copied: Vec<String>,
    /// Pinned board windows and the box being edited inside them (from the previous frame)
    tops: Vec<(egui::ViewportId, Option<egui::Rect>)>,
    /// Button intercepted by Shift+click (until released)
    low_down: Vec<(egui::ViewportId, egui::PointerButton)>,
    /// Window asked to be lowered by Shift+click
    low_click: Vec<egui::ViewportId>,
}

impl SelShared {
    /// Shift+left/right click on a pinned board: intercepted so nothing inside is pressed, and reported as "lower" on release.
    /// Shift+left click inside the box being edited extends the text selection and is left alone
    fn lower_clicks(&mut self, vid: egui::ViewportId, events: &mut Vec<egui::Event>) {
        let edit = self.tops.iter().find(|(v, _)| *v == vid).map(|(_, r)| *r);
        events.retain(|e| {
            let egui::Event::PointerButton { pos, button, pressed, modifiers } = e else { return true };
            if *pressed {
                let left = *button == egui::PointerButton::Primary;
                let Some(edit) = edit else { return true };
                if !modifiers.shift_only() || !(left || *button == egui::PointerButton::Secondary) || (left && edit.map(|r| r.contains(*pos)).unwrap_or(false)) {
                    return true;
                }
                self.low_down.push((vid, *button));
                false
            } else if let Some(i) = self.low_down.iter().position(|d| *d == (vid, *button)) {
                self.low_down.remove(i);
                self.low_click.push(vid);
                false
            } else {
                true
            }
        });
    }
}

/// 1) Receives the selected text egui reports when a selection ends (mouse release) → "copy selection" in the menu
/// 2) Right-clicking a body with selected text (not editing) would make egui clear the selection,
///    so that right click is kept from the text view and reported separately (memo_row opens the menu)
struct SelWatch(std::sync::Arc<std::sync::Mutex<SelShared>>);

impl egui::plugin::Plugin for SelWatch {
    fn debug_name(&self) -> &'static str {
        "SelWatch"
    }
    fn input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        // Tooltips cannot leave the window, so keep them no wider than the window (text wraps)
        if let Some(r) = input.screen_rect.filter(|r| r.width() > 50.0) {
            let w = (r.width() - 24.0).clamp(60.0, 500.0);
            if ctx.global_style().spacing.tooltip_width != w {
                ctx.global_style_mut(|s| s.spacing.tooltip_width = w);
            }
        }
        let vid = input.viewport_id;
        let Ok(mut g) = self.0.lock() else { return };
        g.lower_clicks(vid, &mut input.events);
        let has_press = input.events.iter().any(|e| matches!(e, egui::Event::PointerButton { button: egui::PointerButton::Secondary, pressed: true, .. }));
        let mut swallow = g.swallow_up.contains(&vid);
        if has_press {
            let has_sel = ctx.with_plugin(|s: &mut egui::text_selection::LabelSelectionState| s.has_selection()).unwrap_or(false);
            let mut grabbed = None;
            if has_sel {
                for e in &input.events {
                    if let egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed: true, .. } = e {
                        if g.bodies.iter().any(|(v, r)| *v == vid && r.contains(*pos)) {
                            grabbed = Some(*pos);
                        }
                    }
                }
            }
            if let Some(pos) = grabbed {
                g.ctx_click = Some((vid, pos));
                swallow = true;
                input.events.retain(|e| !matches!(e, egui::Event::PointerButton { button: egui::PointerButton::Secondary, pressed: true, .. }));
            }
        }
        if swallow {
            let before = input.events.len();
            input.events.retain(|e| !matches!(e, egui::Event::PointerButton { button: egui::PointerButton::Secondary, pressed: false, .. }));
            let released = input.events.len() != before;
            g.swallow_up.retain(|v| *v != vid);
            if !released {
                g.swallow_up.push(vid);
            }
        }
    }
    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        // Text with lists: written here as text + HTML, and the plain-text command is dropped.
        // Not on Wayland, where only egui's own clipboard is sure to reach other programs
        let wayland = cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some();
        output.platform_output.commands.retain(|c| match c {
            egui::OutputCommand::CopyText(t) => wayland || t.contains("![") || !listedit::has_list(t) || !clip_text(t),
            _ => true,
        });
        // Copying to other programs: bullets → "- ", checkboxes → ☐ / ✓
        for c in output.platform_output.commands.iter_mut() {
            if let egui::OutputCommand::CopyText(t) = c {
                if t.contains("![") {
                    if let Ok(mut g) = self.0.lock() {
                        g.copied.push(t.clone());
                    }
                }
                *t = listedit::to_plain(t);
            }
        }
        for c in &output.platform_output.commands {
            if let egui::OutputCommand::TextSelectionSettled(t) = c {
                if let Ok(mut g) = self.0.lock() {
                    g.last = Some(t.clone());
                }
            }
        }
    }
}

/// Small bubble below the cursor for 0.5 s after the input language changes (A / ㄱ / 中 / あ ...)
fn ime_bubble(ui: &egui::Ui, out: &egui::text_edit::TextEditOutput, flash: &(Instant, String), col: Color32) {
    if !out.response.response.has_focus() {
        return;
    }
    let Some(r) = out.cursor_range else { return };
    let t = flash.0.elapsed().as_secs_f32();
    if t >= 0.5 {
        return;
    }
    ui.ctx().request_repaint();
    // Steady for 0.3 s, then fades out over 0.2 s
    let a = if t < 0.3 { 1.0 } else { 1.0 - (t - 0.3) / 0.2 };
    let rect = out.galley.pos_from_cursor(r.primary).translate(out.galley_pos.to_vec2());
    let tip = egui::pos2(rect.min.x + 1.0, rect.max.y + 1.0);
    let rad = 7.5;
    let c = egui::pos2(tip.x + 7.0, tip.y + 10.0);
    let fill = col.gamma_multiply(0.85 * a);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("ime_bubble")));
    // Teardrop shape: a circle + a tail pointing at the cursor
    let ang = (tip - c).angle();
    let side = |d: f32| c + egui::Vec2::angled(ang + d) * rad;
    painter.add(egui::Shape::convex_polygon(vec![tip, side(-1.1), side(1.1)], fill, Stroke::NONE));
    painter.circle_filled(c, rad, fill);
    painter.text(c, egui::Align2::CENTER_CENTER, &flash.1, FontId::new(if flash.1.chars().count() > 1 { 7.5 } else { 10.0 }, egui::FontFamily::Name("bold".into())), Color32::WHITE.gamma_multiply(a));
}

fn is_image_path(p: &str) -> bool {
    let ext = std::path::Path::new(p).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    ["png", "jpg", "jpeg", "gif", "bmp"].contains(&ext.as_str())
}

/// Save a pasted image as a PNG file and add it to the attachments. Returns "imgN"
/// kind = file name prefix ("pasted"). File names are always English regardless of the UI language
fn attach_image(m: &mut Memo, img: &egui::ColorImage, kind: &str) -> Result<String, String> {
    let n = m
        .attachments
        .iter()
        .filter_map(|a| a.label.strip_prefix("img").and_then(|x| x.parse::<u32>().ok()))
        .max()
        .unwrap_or(0)
        + 1;
    let label = format!("img{n}");
    let dir = data_dir().join("attachments").join(m.id.to_string());
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = format!("{kind}_{}.png", chrono::Local::now().format("%Y%m%d_%H%M%S"));
    let dest = dir.join(format!("{label}_{name}"));
    let [w, h] = img.size();
    let mut bytes = Vec::with_capacity(w * h * 4);
    for p in img.pixels() {
        bytes.extend_from_slice(&p.to_srgba_unmultiplied());
    }
    let buf = image::RgbaImage::from_raw(w as u32, h as u32, bytes).ok_or(tr("그림 크기 오류"))?;
    buf.save(&dest).map_err(|e| e.to_string())?;
    m.attachments.push(Attachment { label: label.clone(), path: dest.to_string_lossy().into(), orig_name: name, linked: false });
    Ok(label)
}

type ImageCache = std::sync::Mutex<HashMap<String, Option<egui::TextureHandle>>>;

fn image_cache() -> &'static ImageCache {
    static CACHE: std::sync::OnceLock<ImageCache> = std::sync::OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// Drop cached images when a file was deleted or rewritten (so re-attaching the same name does not show the old image)
pub fn forget_image(path: &str) {
    if let Ok(mut c) = image_cache().lock() {
        c.remove(path);
    }
}

/// Image file → texture. Cached after the first read (None is cached if unreadable)
fn image_texture(ctx: &egui::Context, path: &str) -> Option<egui::TextureHandle> {
    let cache = image_cache();
    if let Some(t) = cache.lock().ok()?.get(path) {
        return t.clone();
    }
    let tex = image::open(path).ok().map(|im| {
        let im = if im.width() > 1600 || im.height() > 1600 { im.thumbnail(1600, 1600) } else { im };
        let rgba = im.to_rgba8();
        let ci = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
        ctx.load_texture(format!("img:{path}"), ci, egui::TextureOptions::LINEAR)
    });
    cache.lock().ok()?.insert(path.to_string(), tex.clone());
    tex
}

/// Overlays on the body:
/// - a small image at ![imgN] (hover shows a tooltip of up to 320x240)
/// - a tooltip with the image or file info when hovering an @imgN / @fileN reference
/// - to-do checkboxes (click to toggle) → returns the character position of the clicked checkbox
/// Draws checkboxes, small images and references over the body. With actions (not editing), clicking an image opens the large view and right click opens the attachment menu.
/// Returns: (clicked checkbox position, whether an image was clicked or right-clicked)
fn paint_overlays(ui: &egui::Ui, galley: &egui::Galley, pos: egui::Pos2, text: &str, m: &Memo, salt: Id, mut actions: Option<&mut Vec<Action>>) -> (Option<usize>, bool) {
    let mut img_hit = false;
    let chars: Vec<char> = text.chars().collect();
    let labels: Vec<(String, bool)> = m.attachments.iter().map(|a| (a.label.clone(), is_image_path(&a.path))).collect();
    let clip = ui.clip_rect();
    let painter = ui.painter().with_clip_rect(clip);
    let mut toggled = None;
    // Area occupied by characters a..b, and whether the line runs right to left
    let span = |a: usize, b: usize| -> (egui::Rect, bool) {
        let r0 = galley.pos_from_cursor(egui::text::CCursor::new(a)).translate(pos.to_vec2());
        let r1 = galley.pos_from_cursor(egui::text::CCursor::new(b)).translate(pos.to_vec2());
        let same = (r1.min.y - r0.min.y).abs() < 1.0;
        if same && r1.min.x < r0.min.x {
            return (egui::Rect::from_min_max(egui::pos2(r1.min.x.min(r0.min.x - 6.0), r0.min.y), r0.max), true);
        }
        let x1 = if same { r1.min.x } else { r0.min.x + 22.0 };
        (egui::Rect::from_min_max(egui::pos2(r0.min.x, r0.min.y), egui::pos2(x1.max(r0.min.x + 6.0), r0.max.y)), false)
    };
    for (a, b, k, name) in body_tokens(&chars, &labels) {
        let (slot, rtl) = span(a, b);
        if !slot.intersects(clip) {
            continue;
        }
        let att = m.attachments.iter().find(|x| x.label == name);
        match k {
            4 => {
                // Checkbox
                let h = (slot.height() * 0.62).clamp(9.0, 14.0);
                let bx = egui::Rect::from_center_size(egui::pos2(if rtl { slot.max.x - h * 0.5 - 1.0 } else { slot.min.x + h * 0.5 + 1.0 }, slot.center().y), egui::vec2(h, h));
                let done = chars[a] == listedit::TODO_DONE;
                let hr = ui.interact(bx.expand(2.0).intersect(clip), salt.with(("todo", a)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                let stroke_col = if hr.hovered() { Color32::from_rgb(40, 120, 230) } else { Color32::from_gray(110) };
                painter.rect(bx, 2.0, if done { Color32::from_rgb(40, 120, 230) } else { Color32::from_white_alpha(200) }, Stroke::new(1.2, if done { Color32::from_rgb(40, 120, 230) } else { stroke_col }), egui::StrokeKind::Inside);
                if done {
                    let p = |x: f32, y: f32| egui::pos2(bx.min.x + x * h, bx.min.y + y * h);
                    painter.line(vec![p(0.22, 0.52), p(0.42, 0.72), p(0.78, 0.28)], Stroke::new(1.8, Color32::WHITE));
                }
                if hr.clicked() {
                    toggled = Some(a);
                }
            }
            3 => {
                let slot = slot.shrink2(egui::vec2(0.0, 1.0));
                let Some(att) = att else { continue };
                if let Some(tex) = image_texture(ui.ctx(), &att.path) {
                    let sz = tex.resolution_vec2();
                    let kk = (slot.width() / sz.x).min(slot.height() / sz.y);
                    let r = egui::Rect::from_center_size(slot.center(), sz * kk);
                    painter.image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                    painter.rect_stroke(r, 1.0, Stroke::new(1.0, Color32::from_gray(150)), egui::StrokeKind::Outside);
                } else {
                    painter.text(slot.center(), egui::Align2::CENTER_CENTER, "🖼", FontId::proportional(12.0), Color32::GRAY);
                }
                let Some(acts) = actions.as_deref_mut() else {
                    // While editing: drag an image to another place in the body
                    let hr = ui.interact(slot.intersect(clip), salt.with(("thumb", a)), Sense::drag()).on_hover_cursor(egui::CursorIcon::Grab);
                    if hr.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                        if let Some(pp) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                            let c = galley.cursor_from_pos(pp - pos);
                            let cr = galley.pos_from_cursor(c).translate(pos.to_vec2());
                            painter.vline(cr.min.x, cr.y_range(), Stroke::new(2.0, Color32::from_rgb(40, 120, 230)));
                            // The dragged image, faint, next to the mouse
                            if let Some(tex) = image_texture(ui.ctx(), &att.path) {
                                let sz = tex.resolution_vec2();
                                let kk = (slot.width() / sz.x).min(slot.height() / sz.y);
                                let lp = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, salt.with("thumb_drag")));
                                lp.image(tex.id(), egui::Rect::from_min_size(pp + Vec2::new(8.0, 8.0), sz * kk), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE.gamma_multiply(0.7));
                            }
                        }
                    } else {
                        attachment_tooltip(ui, hr.clone(), att);
                    }
                    if hr.drag_stopped() {
                        if let Some(pp) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                            let to = galley.cursor_from_pos(pp - pos).index.0;
                            if to < a || to > b {
                                ui.ctx().data_mut(|d| d.insert_temp(Id::new(("img_move", m.id)), (a, b, to)));
                                ui.ctx().request_repaint();
                            }
                        }
                    }
                    continue;
                };
                // Hand cursor; click = large image window (click again or outside to close), right click = attachment menu
                let tid = salt.with(("thumb", a));
                let hr = ui.interact(slot.intersect(clip), tid, Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::PointingHand);
                let open_id = Id::new(("thumb_open", m.id, a));
                let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
                if hr.clicked() {
                    open = !open;
                    img_hit = true;
                } else if open && ui.ctx().input(|i| i.pointer.any_pressed()) && !hr.contains_pointer() {
                    open = false;
                }
                if hr.secondary_clicked() {
                    img_hit = true;
                }
                if let Some(i) = m.attachments.iter().position(|x| x.label == name) {
                    hr.context_menu(|ui| att_menu(ui, m, i, acts));
                }
                ui.ctx().data_mut(|d| d.insert_temp(open_id, open));
                if open {
                    egui::Area::new(Id::new(("thumb_pop", m.id, a)))
                        .order(egui::Order::Tooltip)
                        .fixed_pos(slot.left_bottom() + Vec2::new(0.0, 4.0))
                        .constrain(true)
                        .show(ui.ctx(), |ui| {
                            egui::Frame::popup(ui.style()).show(ui, |ui| attachment_info(ui, att));
                        });
                } else {
                    attachment_tooltip(ui, hr, att);
                }
            }
            1 => {
                let Some(att) = att else { continue };
                // Hand cursor. When viewing, a click opens the attachment (when editing it only places the cursor)
                let viewing = actions.is_some();
                let hr = ui.interact(slot.intersect(clip), salt.with(("cite", a)), if viewing { Sense::click() } else { Sense::hover() }).on_hover_cursor(egui::CursorIcon::PointingHand);
                if viewing && hr.clicked() {
                    if let Some(acts) = actions.as_deref_mut() {
                        acts.push(Action::Open(att.path.clone()));
                    }
                    img_hit = true;
                }
                attachment_tooltip(ui, hr, att);
            }
            _ => {}
        }
    }
    (toggled, img_hit)
}

/// Attachment tooltip: the image (up to 320x240), or file name, size and location
fn attachment_tooltip(ui: &egui::Ui, hr: egui::Response, a: &Attachment) {
    hr.on_hover_ui(|ui| attachment_info(ui, a));
}

/// The image (up to 320x240), or file name, size and location
fn attachment_info(ui: &mut egui::Ui, a: &Attachment) {
    let tex = if is_image_path(&a.path) { image_texture(ui.ctx(), &a.path) } else { None };
    {
        if let Some(tex) = tex {
            let sz = tex.resolution_vec2();
            let k = (320.0 / sz.x).min(240.0 / sz.y).min(1.0);
            ui.add(egui::Image::new((tex.id(), sz * k)));
            ui.label(RichText::new(format!("@{}  ·  {}", a.label, a.orig_name)).small().weak());
        } else {
            ui.label(RichText::new(format!("📎 {}", a.orig_name)).strong());
            let size = std::fs::metadata(&a.path).map(|md| md.len()).ok();
            let size_t = match size {
                Some(n) if n >= 1 << 20 => format!("{:.1} MB", n as f64 / (1u64 << 20) as f64),
                Some(n) if n >= 1 << 10 => format!("{:.1} KB", n as f64 / 1024.0),
                Some(n) => format!("{n} B"),
                None => tr("(파일을 찾을 수 없음)").into(),
            };
            ui.label(RichText::new(format!("@{} · {}", a.label, size_t)).small());
            ui.label(RichText::new(&a.path).small().weak());
        }
    }
}

fn project_fill(p: &Project) -> Color32 {
    match p.custom_color {
        Some(x) => c(x),
        None => c(NOTE_COLORS[p.color % NOTE_COLORS.len()].1),
    }
}

enum Pick {
    Preset(usize),
    Custom([u8; 3]),
}

/// Colors offered in the picker (numbers are the stored indices). An odd count + the 'other color' button = two rows of six
const NOTE_SHOW: [usize; 11] = [0, 6, 12, 2, 3, 4, 8, 7, 1, 14, 15];
const BG_SHOW: [usize; 11] = [0, 1, 6, 11, 2, 5, 3, 4, 16, 18, 7];

/// Color picker: 11 pale color circles + an 'other color' button (exactly two rows of six)
/// 'Other color' opens a hue bar + an intensity bar below (mostly pale, since it is for backgrounds)
fn swatches(ui: &mut egui::Ui, colors: &[(&'static str, [u8; 3])], selected: Option<usize>, custom: Option<[u8; 3]>, current: Color32, first_is_auto: bool, pick_id: Id) -> Option<Pick> {
    let mut out = None;
    let d = 20.0;
    let gap = 6.0;
    let per_row = 6;
    let open_id = pick_id.with("open");
    let mut open = ui.data(|x| x.get_temp::<bool>(open_id).unwrap_or(false));
    let show: Vec<usize> = if colors.len() == NOTE_COLORS.len() { NOTE_SHOW.to_vec() } else if colors.len() == BG_COLORS.len() { BG_SHOW.to_vec() } else { (0..colors.len()).collect() };
    let n = show.len() + 1;
    let indent = 14.0;
    for row in 0..n.div_ceil(per_row) {
        ui.horizontal(|ui| {
            ui.add_space(indent);
            ui.spacing_mut().item_spacing.x = gap;
            for k in row * per_row..((row + 1) * per_row).min(n) {
                let (rect, r) = ui.allocate_exact_size(egui::vec2(d, d), Sense::click());
                let ctr = rect.center();
                let rad = d * 0.5 - 1.0;
                let p = ui.painter();
                if k == show.len() {
                    // 'Other color' button: rainbow ring + the current custom color in the middle (white if none)
                    let segs = 24;
                    for sgi in 0..segs {
                        let a0 = sgi as f32 / segs as f32 * std::f32::consts::TAU;
                        let a1 = (sgi + 1) as f32 / segs as f32 * std::f32::consts::TAU;
                        let col: Color32 = egui::ecolor::Hsva::new(sgi as f32 / segs as f32, 0.55, 1.0, 1.0).into();
                        p.add(egui::Shape::convex_polygon(vec![ctr, ctr + egui::Vec2::angled(a0) * rad, ctr + egui::Vec2::angled(a1) * rad], col, Stroke::NONE));
                    }
                    p.circle_filled(ctr, rad * 0.5, custom.map(c).unwrap_or(Color32::WHITE));
                    let st = if open || custom.is_some() { Stroke::new(2.0, Color32::from_rgb(40, 110, 220)) } else if r.hovered() { Stroke::new(1.5, Color32::from_gray(90)) } else { Stroke::new(1.0, Color32::from_gray(170)) };
                    p.circle_stroke(ctr, rad, st);
                    if r.on_hover_text(tr("다른 색 고르기")).clicked() {
                        open = !open;
                    }
                    continue;
                }
                let idx = show[k];
                let (name, rgb) = colors[idx];
                let sel = selected == Some(idx);
                if first_is_auto && idx == 0 {
                    p.circle_filled(ctr, rad, Color32::WHITE);
                    p.add(egui::Shape::dashed_line(&[ctr + egui::vec2(-rad * 0.6, rad * 0.6), ctr + egui::vec2(rad * 0.6, -rad * 0.6)], Stroke::new(1.0, Color32::GRAY), 2.0, 2.0));
                } else {
                    p.circle_filled(ctr, rad, c(rgb));
                }
                let st = if sel { Stroke::new(2.0, Color32::from_rgb(40, 110, 220)) } else if r.hovered() { Stroke::new(1.5, Color32::from_gray(90)) } else { Stroke::new(1.0, Color32::from_gray(170)) };
                p.circle_stroke(ctr, rad, st);
                if r.on_hover_text(if first_is_auto && idx == 0 { tr("자동 (그룹색 따름)") } else { tr(name) }).clicked() {
                    out = Some(Pick::Preset(idx));
                }
            }
        });
    }
    if open {
        // Current color → (hue, intensity)
        let cur = custom.map(c).unwrap_or(current);
        let hsva = egui::ecolor::Hsva::from(cur);
        let hk = pick_id.with("hue");
        let sk = pick_id.with("sat");
        let mut h = ui.data(|x| x.get_temp::<f32>(hk)).unwrap_or(hsva.h);
        let mut sat = ui.data(|x| x.get_temp::<f32>(sk)).unwrap_or((hsva.s / 0.6).clamp(0.0, 1.0));
        let w = d * per_row as f32 + gap * (per_row as f32 - 1.0);
        let mut changed = false;
        ui.add_space(4.0);
        // Hue bar
        ui.horizontal(|ui| {
            ui.add_space(indent);
            let (r, resp) = ui.allocate_exact_size(egui::vec2(w, 14.0), Sense::click_and_drag());
            let p = ui.painter();
            let steps = 48;
            for i in 0..steps {
                let x0 = r.left() + r.width() * i as f32 / steps as f32;
                let x1 = r.left() + r.width() * (i + 1) as f32 / steps as f32;
                let col: Color32 = egui::ecolor::Hsva::new(i as f32 / steps as f32, 0.55, 1.0, 1.0).into();
                p.rect_filled(egui::Rect::from_min_max(egui::pos2(x0, r.top()), egui::pos2(x1 + 0.5, r.bottom())), 0.0, col);
            }
            p.rect_stroke(r, 7.0, Stroke::new(1.0, Color32::from_gray(170)), egui::StrokeKind::Inside);
            let kx = r.left() + r.width() * h;
            p.circle(egui::pos2(kx, r.center().y), 6.0, Color32::WHITE, Stroke::new(1.5, Color32::from_gray(60)));
            if let Some(pos) = resp.interact_pointer_pos() {
                if resp.clicked() || resp.dragged() {
                    h = ((pos.x - r.left()) / r.width()).clamp(0.0, 0.999);
                    changed = true;
                }
            }
            resp.on_hover_text(tr("색상"));
        });
        ui.add_space(3.0);
        // Intensity bar (white → slightly deep pastel)
        ui.horizontal(|ui| {
            ui.add_space(indent);
            let (r, resp) = ui.allocate_exact_size(egui::vec2(w, 14.0), Sense::click_and_drag());
            let p = ui.painter();
            let steps = 32;
            for i in 0..steps {
                let x0 = r.left() + r.width() * i as f32 / steps as f32;
                let x1 = r.left() + r.width() * (i + 1) as f32 / steps as f32;
                let col: Color32 = egui::ecolor::Hsva::new(h, 0.6 * i as f32 / steps as f32, 1.0, 1.0).into();
                p.rect_filled(egui::Rect::from_min_max(egui::pos2(x0, r.top()), egui::pos2(x1 + 0.5, r.bottom())), 0.0, col);
            }
            p.rect_stroke(r, 7.0, Stroke::new(1.0, Color32::from_gray(170)), egui::StrokeKind::Inside);
            let kx = r.left() + r.width() * sat;
            p.circle(egui::pos2(kx, r.center().y), 6.0, Color32::WHITE, Stroke::new(1.5, Color32::from_gray(60)));
            if let Some(pos) = resp.interact_pointer_pos() {
                if resp.clicked() || resp.dragged() {
                    sat = ((pos.x - r.left()) / r.width()).clamp(0.0, 1.0);
                    changed = true;
                }
            }
            resp.on_hover_text(tr("진하기"));
        });
        ui.data_mut(|x| {
            x.insert_temp(hk, h);
            x.insert_temp(sk, sat);
        });
        if changed {
            let col: Color32 = egui::ecolor::Hsva::new(h, 0.6 * sat, 1.0, 1.0).into();
            out = Some(Pick::Custom([col.r(), col.g(), col.b()]));
        }
    }
    ui.data_mut(|x| x.insert_temp(open_id, open));
    out
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace("  ", " &nbsp;")
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for ch in data.chunks(3) {
        let b = [ch[0], *ch.get(1).unwrap_or(&0), *ch.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if ch.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if ch.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

// ----------------------------------------------------------------------
// Screen capture
// ----------------------------------------------------------------------
impl MemoApp {
    /// Every frame: when a pending capture is due, grab the screen, and open the selection window for a rectangle
    fn capture_tick(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.cap_job {
            let left = job.due.saturating_duration_since(Instant::now());
            if left.is_zero() {
                let job = self.cap_job.take().unwrap();
                match crate::capture::grab() {
                    Ok(shot) => {
                        if let Some(r) = job.repeat {
                            // Same rectangle as last time
                            let img = crop(&shot, r);
                            self.capture_done(ctx, job.target, img, CaptureSpec { region: true, rect: r, delay: job.delay });
                        } else if job.region || job.window {
                            let wins = job.window.then(crate::capture::windows);
                            let [w, h] = [shot.img.width() as usize, shot.img.height() as usize];
                            let ci = egui::ColorImage::from_rgba_unmultiplied([w, h], shot.img.as_raw());
                            let tex = ctx.load_texture("capture_shot", ci, egui::TextureOptions::LINEAR);
                            self.cap_sel = Some(CaptureSel { target: job.target, shot, tex, start: None, cur: None, delay: job.delay, frames: 0, gif: job.gif, wins });
                        } else {
                            let (ox, oy) = shot.origin;
                            let rect = [ox, oy, shot.img.width() as i32, shot.img.height() as i32];
                            let img = shot.img;
                            self.capture_done(ctx, job.target, img, CaptureSpec { region: false, rect, delay: job.delay });
                        }
                    }
                    Err(e) => self.status = trf("화면 캡처 실패: {}", &[&e]),
                }
            } else {
                // Remaining time (only with a delay; a small window next to the mouse)
                if job.delay > 0 {
                    let secs = left.as_secs_f32().ceil() as u32;
                    let pos = self.last_ptr.unwrap_or(egui::pos2(300.0, 300.0)) + Vec2::new(16.0, 16.0);
                    let b = egui::ViewportBuilder::default()
                        .with_title("capture countdown")
                        .with_decorations(false)
                        .with_taskbar(false)
                        .with_resizable(false)
                        .with_position(pos)
                        .with_inner_size([64.0, 40.0])
                        .with_window_level(egui::WindowLevel::AlwaysOnTop);
                    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("cap_count"), b, |ui, _| {
                        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(40, 40, 48))).show(ui, |ui| {
                            ui.centered_and_justified(|ui| {
                                ui.label(RichText::new(format!("📷 {secs}")).size(18.0).color(Color32::WHITE));
                            });
                        });
                    });
                }
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
        self.capture_select_window(ctx);
        self.gif_tick(ctx);
    }

    /// Rectangle selection: show the grabbed screen full-size and drag to select (Esc or right click = cancel)
    fn capture_select_window(&mut self, ctx: &egui::Context) {
        let Some(sel) = &mut self.cap_sel else { return };
        let ppp = self.native_ppp.max(0.5);
        let (iw, ih) = (sel.shot.img.width() as f32, sel.shot.img.height() as f32);
        let (ox, oy) = sel.shot.origin;
        let b = egui::ViewportBuilder::default()
            .with_title("capture")
            .with_decorations(false)
            .with_taskbar(false)
            .with_resizable(false)
            .with_position(egui::pos2(ox as f32 / ppp, oy as f32 / ppp))
            .with_inner_size([iw / ppp, ih / ppp])
            .with_window_level(egui::WindowLevel::AlwaysOnTop);
        let mut result: Option<Option<[i32; 4]>> = None;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("cap_sel"), b, |ui, _| {
            let vctx = ui.ctx().clone();
            sel.frames += 1;
            if sel.frames == 2 {
                vctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            let full = vctx.content_rect();
            let painter = ui.painter().clone();
            painter.image(sel.tex.id(), full, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            let resp = ui.interact(full, Id::new("cap_area"), Sense::click_and_drag());
            vctx.set_cursor_icon(egui::CursorIcon::Crosshair);
            if resp.drag_started() {
                // From the pressed position (not where the drag was detected)
                sel.start = vctx.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos());
            }
            if resp.dragged() || resp.drag_stopped() {
                sel.cur = resp.interact_pointer_pos().or(sel.cur);
            }
            let dim = Color32::from_black_alpha(110);
            let sel_rect = match (sel.start, sel.cur) {
                (Some(a), Some(b)) => Some(egui::Rect::from_two_pos(a, b)),
                _ => None,
            };
            // Window picking: highlight the front window under the mouse; click selects it (dragging selects a rectangle)
            let sx0 = iw / full.width();
            let sy0 = ih / full.height();
            let to_screen = |p: egui::Pos2| (((p.x - full.min.x) * sx0).round() as i32 + ox, ((p.y - full.min.y) * sy0).round() as i32 + oy);
            let to_local = |r: [i32; 4]| egui::Rect::from_min_size(egui::pos2((r[0] - ox) as f32 / sx0 + full.min.x, (r[1] - oy) as f32 / sy0 + full.min.y), Vec2::new(r[2] as f32 / sx0, r[3] as f32 / sy0));
            let hover_win: Option<[i32; 4]> = match (&sel.wins, sel_rect, vctx.input(|i| i.pointer.hover_pos())) {
                (Some(ws), None, Some(hp)) => {
                    let (x, y) = to_screen(hp);
                    ws.iter().find(|r| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]).copied()
                }
                _ => None,
            };
            let sel_rect = sel_rect.or(hover_win.map(|r| to_local(r).intersect(full)));
            match sel_rect {
                Some(r) => {
                    // Darken only outside the selection
                    painter.rect_filled(egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, r.min.y)), 0.0, dim);
                    painter.rect_filled(egui::Rect::from_min_max(egui::pos2(full.min.x, r.max.y), full.max), 0.0, dim);
                    painter.rect_filled(egui::Rect::from_min_max(egui::pos2(full.min.x, r.min.y), egui::pos2(r.min.x, r.max.y)), 0.0, dim);
                    painter.rect_filled(egui::Rect::from_min_max(egui::pos2(r.max.x, r.min.y), egui::pos2(full.max.x, r.max.y)), 0.0, dim);
                    painter.rect_stroke(r, 0.0, Stroke::new(1.5, Color32::from_rgb(40, 140, 255)), egui::StrokeKind::Outside);
                    let sx = iw / full.width();
                    let sy = ih / full.height();
                    let txt = format!("{} × {}", (r.width() * sx).round(), (r.height() * sy).round());
                    painter.text(r.left_top() + Vec2::new(0.0, -4.0), egui::Align2::LEFT_BOTTOM, txt, FontId::proportional(12.0), Color32::WHITE);
                }
                None => {
                    painter.rect_filled(full, 0.0, Color32::from_black_alpha(60));
                    let hint = if sel.wins.is_some() { tr("캡처할 창을 누르세요 (끌면 사각 영역) · Esc = 취소") } else { tr("끌어서 캡처할 영역을 고르세요 · Esc = 취소") };
                    let g = painter.layout_no_wrap(hint.to_string(), FontId::proportional(16.0), Color32::WHITE);
                    let at = full.center_top() + Vec2::new(-g.size().x / 2.0, 40.0);
                    painter.rect_filled(egui::Rect::from_min_size(at - Vec2::new(12.0, 8.0), g.size() + Vec2::new(24.0, 16.0)), 8.0, Color32::from_black_alpha(170));
                    painter.galley(at, g, Color32::WHITE);
                }
            }
            if resp.clicked() {
                if let Some(r) = hover_win {
                    // Crop parts outside the screen
                    let x0 = r[0].max(ox);
                    let y0 = r[1].max(oy);
                    let x1 = (r[0] + r[2]).min(ox + iw as i32);
                    let y1 = (r[1] + r[3]).min(oy + ih as i32);
                    if x1 - x0 >= 3 && y1 - y0 >= 3 {
                        result = Some(Some([x0, y0, x1 - x0, y1 - y0]));
                    }
                }
            }
            if resp.drag_stopped() {
                if let Some(r) = sel_rect {
                    let sx = iw / full.width();
                    let sy = ih / full.height();
                    let x = ((r.min.x - full.min.x) * sx).round() as i32;
                    let y = ((r.min.y - full.min.y) * sy).round() as i32;
                    let w = (r.width() * sx).round() as i32;
                    let h = (r.height() * sy).round() as i32;
                    result = Some(if w >= 3 && h >= 3 { Some([x + ox, y + oy, w, h]) } else { None });
                }
            }
            if vctx.input(|i| i.key_pressed(egui::Key::Escape) || i.viewport().close_requested()) || resp.secondary_clicked() {
                result = Some(None);
            }
        });
        if let Some(r) = result {
            let sel = self.cap_sel.take().unwrap();
            match r {
                Some(rect) if sel.gif => {
                    self.db.settings.gif.last_rect = Some(rect);
                    self.touch();
                    // The start delay counts from after the selection (0 = immediately)
                    let due = Instant::now() + std::time::Duration::from_millis(sel.delay as u64 * 1000);
                    self.gif_wait = Some((sel.target, due, Some(rect)));
                }
                Some(rect) => {
                    let img = crop(&sel.shot, rect);
                    self.capture_done(ctx, sel.target, img, CaptureSpec { region: true, rect, delay: sel.delay });
                }
                None => self.status = tr("캡처를 취소했습니다.").into(),
            }
        } else {
            ctx.request_repaint();
        }
    }

    /// Put a captured image into a note: at the cursor of the note being edited, or in a new note when started from the board
    fn capture_done(&mut self, ctx: &egui::Context, target: CapTarget, img: image::RgbaImage, spec: CaptureSpec) {
        self.db.settings.last_capture = Some(spec);
        // Also put it on the clipboard (to paste straight into other apps)
        let copied = clip_copy_image(&img);
        match self.place_capture(ctx, target, "img", "png", |to| img.save(to).map_err(|e| e.to_string())) {
            Ok((label, id)) => {
                self.status = if copied { trf("@{} 화면 캡처를 넣고 클립보드에도 복사했습니다.", &[&label]) } else { trf("@{} 화면 캡처를 넣었습니다.", &[&label]) };
                if matches!(target, CapTarget::NewIn(_)) {
                    self.selected = Some(id);
                }
            }
            Err(e) => self.status = trf("화면 캡처 저장 실패: {}", &[&e]),
        }
        self.touch();
    }
}

/// Crop a rectangle (screen coordinates) from the captured screen
fn crop(shot: &crate::capture::Shot, r: [i32; 4]) -> image::RgbaImage {
    let (ox, oy) = shot.origin;
    let (w, h) = (shot.img.width() as i32, shot.img.height() as i32);
    let x = (r[0] - ox).clamp(0, w - 1);
    let y = (r[1] - oy).clamp(0, h - 1);
    let cw = r[2].clamp(1, w - x);
    let ch = r[3].clamp(1, h - y);
    image::imageops::crop_imm(&shot.img, x as u32, y as u32, cw as u32, ch as u32).to_image()
}

/// One bottom tag: a short paper strip with a pointed left end and a string hole + shadow + folded corner at the bottom right
fn paint_tag(pt: &egui::Painter, r: egui::Rect, fill: Color32, hot: bool, text: &str, font: &FontId) {
    let lift = if hot { -1.0 } else { 0.0 };
    let q = r.shrink2(Vec2::new(1.0, 2.0)).translate(Vec2::new(0.0, lift));
    let nose = 7.0;
    let fold = 5.0;
    let shape = |o: Vec2| -> Vec<egui::Pos2> {
        vec![
            egui::pos2(q.left(), q.center().y) + o,
            egui::pos2(q.left() + nose, q.top()) + o,
            egui::pos2(q.right(), q.top()) + o,
            egui::pos2(q.right(), q.bottom() - fold) + o,
            egui::pos2(q.right() - fold, q.bottom()) + o,
            egui::pos2(q.left() + nose, q.bottom()) + o,
        ]
    };
    pt.add(egui::Shape::convex_polygon(shape(Vec2::new(1.5, if hot { 2.5 } else { 1.5 })), Color32::from_black_alpha(45), Stroke::NONE));
    let edge = if hot { Color32::from_rgb(40, 120, 230) } else { darker(fill, 0.55) };
    pt.add(egui::Shape::convex_polygon(shape(Vec2::ZERO), fill, Stroke::new(if hot { 1.4 } else { 0.8 }, edge)));
    pt.add(egui::Shape::convex_polygon(
        vec![egui::pos2(q.right(), q.bottom() - fold), egui::pos2(q.right() - fold, q.bottom()), egui::pos2(q.right() - fold, q.bottom() - fold)],
        darker(fill, 0.85),
        Stroke::new(0.6, edge),
    ));
    let hole = egui::pos2(q.left() + nose - 0.5, q.center().y);
    pt.circle(hole, 2.0, Color32::from_white_alpha(230), Stroke::new(0.8, edge));
    pt.text(egui::pos2(r.left() + 14.0, q.center().y), egui::Align2::LEFT_CENTER, text, font.clone(), if fill.r().max(fill.g()).max(fill.b()) < 128 { capbox::INK } else { Color32::from_gray(35) });
}

// ---- GIF recording: settings → (region selection) → recording (small indicator window, stop button) → into the note
impl MemoApp {
    /// Recording settings: region, frames per second, length, start delay
    fn gif_setup_window(&mut self, ctx: &egui::Context) {
        let Some(target) = self.gif_setup else { return };
        let mut spec = self.db.settings.gif;
        let mut delay = self.db.settings.capture_delay;
        let mut close = false;
        let mut start = false;
        let size = self.fitted("gif_setup", [GIF_SETUP_W, 240.0]);
        let pos = self.dialog_pos(ctx, "gifpos", size);
        let title = tr("화면 녹화").to_string();
        let mp4_ok = crate::videorec::available();
        let b = egui::ViewportBuilder::default()
            .with_title(title.clone())
            .with_decorations(false)
            .with_taskbar(false)
            .with_resizable(false)
            .with_position(pos)
            .with_inner_size(size)
            .with_window_level(egui::WindowLevel::AlwaysOnTop);
        let mut want = size;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("gif_setup"), b, |ui, _| {
            let vctx = ui.ctx().clone();
            // If a list is open, Esc closes only that list
            // (egui closes the list as soon as Esc arrives, so check whether it was open last frame)
            let list_open = Id::new("gif_list_open");
            let was_open = vctx.data(|d| d.get_temp::<bool>(list_open)).unwrap_or(false);
            if vctx.input(|i| i.viewport().close_requested()) || (vctx.input(|i| i.key_pressed(egui::Key::Escape)) && !was_open) {
                close = true;
            }
            let wbg = ui.visuals().window_fill;
            if crate::chrome::title_bar(ui, Id::new("gif_setup"), &title, darker(wbg, 0.94), Color32::from_gray(40)) {
                close = true;
            }
            egui::CentralPanel::default().show(ui, |ui| {
                want = crate::chrome::fit_body(ui, GIF_SETUP_W, crate::chrome::TITLE_H, |ui| {
                    egui::Grid::new("gifgrid").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                        ui.label(tr("형식"));
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            ui.selectable_value(&mut spec.mp4, false, "GIF");
                            let r = ui.add_enabled_ui(mp4_ok, |ui| ui.selectable_value(&mut spec.mp4, true, "MP4 (H.264)")).response;
                            if !mp4_ok {
                                r.on_disabled_hover_text(tr("Linux 에서는 ffmpeg 가 설치되어 있어야 MP4 로 녹화할 수 있습니다."));
                            }
                        });
                        ui.end_row();
                        let mp4_on = spec.mp4 && mp4_ok;
                        if !mp4_on && spec.fps > 20 {
                            spec.fps = 20;
                        }
                        ui.label(tr("영역"));
                        let last = match spec.last_rect {
                            Some(r) => trf("직전 영역 ({} × {})", &[&r[2], &r[3]]),
                            None => tr("직전 영역").to_string(),
                        };
                        let areas = [(0u8, tr("화면 전체").to_string(), true), (1, tr("사각 영역 고르기").to_string(), true), (3, tr("창 고르기").to_string(), true), (2, last, spec.last_rect.is_some())];
                        pick_list(ui, "gif_area", &mut spec.area, &areas);
                        ui.end_row();
                        ui.label(tr("초당 장수"));
                        let rates: &[u32] = if mp4_on { &[5, 8, 10, 15, 20, 24, 25, 30] } else { &[5, 8, 10, 15, 20] };
                        pick_list(ui, "gif_fps", &mut spec.fps, &rates.iter().map(|f| (*f, f.to_string(), true)).collect::<Vec<_>>());
                        ui.end_row();
                        ui.label(tr("길이"));
                        pick_list(ui, "gif_secs", &mut spec.secs, &[3u32, 5, 10, 15, 30].map(|t| (t, trf("{}초", &[&t]), true)));
                        ui.end_row();
                        ui.label(tr("시작 지연"));
                        pick_list(ui, "gif_delay", &mut delay, &[0u32, 1, 3, 5].map(|d| (d, if d == 0 { tr("바로").to_string() } else { trf("{}초", &[&d]) }, true)));
                        ui.end_row();
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button(RichText::new(tr("● 녹화 시작")).color(Color32::from_rgb(150, 60, 60))).clicked() {
                            start = true;
                        }
                        if ui.button(tr("취소")).clicked() {
                            close = true;
                        }
                    });
                    let note = if spec.mp4 && mp4_ok { tr("긴 쪽 최대 1920px로 줄여 저장") } else { tr("긴 쪽 최대 960px로 줄여 저장") };
                    ui.label(RichText::new(note).small().weak());
                });
            });
            let full = ui.ctx().content_rect();
            ui.painter().rect_stroke(full, 0.0, Stroke::new(1.0, Color32::from_gray(160)), egui::StrokeKind::Inside);
            let now_open = vctx.any_popup_open();
            vctx.data_mut(|d| d.insert_temp(list_open, now_open));
        });
        // Tall enough to show the longest list (8 frame rates) when opened
        want.y = want.y.max(240.0);
        self.fit_to(ctx, "gif_setup", want);
        if spec != self.db.settings.gif || delay != self.db.settings.capture_delay {
            if spec.area == 2 && spec.last_rect.is_none() {
                spec.area = 1;
            }
            self.db.settings.gif = spec;
            self.db.settings.capture_delay = delay;
            self.touch();
        }
        if start {
            self.gif_setup = None;
            self.forget("gifpos", "gif_setup");
            let due = Instant::now() + std::time::Duration::from_millis(400 + delay as u64 * 1000);
            match spec.area {
                // Pick the region (window) first, then count the start delay
                1 | 3 => self.cap_job = Some(CaptureJob { target, region: spec.area == 1, window: spec.area == 3, repeat: None, due: Instant::now() + std::time::Duration::from_millis(400), delay, gif: true }),
                2 => self.gif_wait = Some((target, due, spec.last_rect)),
                _ => self.gif_wait = Some((target, due, None)),
            }
            ctx.request_repaint();
        } else if close {
            self.gif_setup = None;
            self.forget("gifpos", "gif_setup");
        }
    }

    /// Start recording: a worker thread receives the frames and writes the GIF (so the UI does not freeze)
    fn gif_start(&mut self, target: CapTarget, rect: Option<[i32; 4]>) {
        let spec = self.db.settings.gif;
        let fps = spec.fps.clamp(1, 30);
        let mp4 = spec.mp4 && crate::videorec::available();
        let (tx, rx) = std::sync::mpsc::channel::<(image::RgbaImage, f32)>();
        let ext = if mp4 { "mp4" } else { "gif" };
        let path = std::env::temp_dir().join(format!("recording_{}.{ext}", Local::now().format("%Y%m%d_%H%M%S")));
        let out = path.clone();
        let worker = std::thread::spawn(move || -> Result<std::path::PathBuf, String> {
            if mp4 {
                // The first frame sets the size. Time lost to delays is filled by repeating the frame (so playback runs at real speed)
                let mut w: Option<crate::videorec::Writer> = None;
                for (img, t) in rx {
                    if w.is_none() {
                        // Keep the first frame as a thumbnail (so the video need not be decoded later)
                        let _ = image::imageops::thumbnail(&img, (img.width() * 270 / img.height().max(1)).clamp(1, 480), 270).save(rec_thumb(&out));
                        w = Some(crate::videorec::Writer::new(&out, img.width(), img.height(), fps)?);
                    }
                    let wr = w.as_mut().unwrap();
                    let want = (t * fps as f32).round() as u64 + 1;
                    let n = want.saturating_sub(wr.frames()).clamp(1, fps as u64 * 2) as u32;
                    if let Err(e) = wr.frame(&img, n) {
                        let _ = std::fs::remove_file(&out);
                        return Err(e);
                    }
                }
                return match w {
                    Some(wr) => match wr.finish() {
                        Ok(()) => Ok(out),
                        Err(e) => {
                            let _ = std::fs::remove_file(&out);
                            Err(e)
                        }
                    },
                    None => Err(tr("찍힌 장면이 없습니다").into()),
                };
            }
            use image::codecs::gif::{GifEncoder, Repeat};
            let f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
            let mut enc = GifEncoder::new_with_speed(std::io::BufWriter::new(f), 10);
            enc.set_repeat(Repeat::Infinite).map_err(|e| e.to_string())?;
            let delay = image::Delay::from_numer_denom_ms(1000, fps);
            let mut n = 0;
            for (img, _) in rx {
                enc.encode_frame(image::Frame::from_parts(img, 0, 0, delay)).map_err(|e| e.to_string())?;
                n += 1;
            }
            drop(enc);
            if n == 0 {
                let _ = std::fs::remove_file(&out);
                return Err(tr("찍힌 장면이 없습니다").into());
            }
            Ok(out)
        });
        let now = Instant::now();
        self.gif_rec = Some(GifRec {
            target,
            rect,
            fps,
            start: now,
            end: now + std::time::Duration::from_secs(spec.secs.clamp(1, 60) as u64),
            next: now,
            frames: 0,
            mp4,
            tx: Some(tx),
            worker: Some(worker),
        });
    }

    fn gif_tick(&mut self, ctx: &egui::Context) {
        self.gif_setup_window(ctx);
        // Waiting to start (delay)
        if let Some((target, due, rect)) = self.gif_wait {
            let left = due.saturating_duration_since(Instant::now());
            if left.is_zero() {
                self.gif_wait = None;
                self.gif_start(target, rect);
            } else {
                // Seconds left: a small window above the region (top left for the whole screen), so it is not recorded
                if left.as_millis() > 450 {
                    let secs = left.as_secs_f32().ceil() as u32;
                    let ppp = self.native_ppp.max(0.5);
                    let pos = match rect {
                        Some(r) if r[1] as f32 / ppp > 46.0 => egui::pos2(r[0] as f32 / ppp, r[1] as f32 / ppp - 44.0),
                        Some(r) => egui::pos2(r[0] as f32 / ppp, (r[1] + r[3]) as f32 / ppp + 6.0),
                        None => egui::pos2(8.0, 8.0),
                    };
                    let b = egui::ViewportBuilder::default()
                        .with_title("record countdown")
                        .with_decorations(false)
                        .with_taskbar(false)
                        .with_resizable(false)
                        .with_position(pos)
                        .with_inner_size([64.0, 40.0])
                        .with_window_level(egui::WindowLevel::AlwaysOnTop);
                    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("rec_count"), b, |ui, _| {
                        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(40, 40, 48))).show(ui, |ui| {
                            ui.centered_and_justified(|ui| {
                                ui.label(RichText::new(format!("● {secs}")).size(18.0).color(Color32::from_rgb(230, 120, 120)));
                            });
                        });
                    });
                }
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
        let Some(rec) = &mut self.gif_rec else { return };
        let now = Instant::now();
        if rec.tx.is_some() {
            // Recording: one frame per interval
            if now >= rec.next && now < rec.end {
                match crate::capture::grab() {
                    Ok(shot) => {
                        let img = match rec.rect {
                            Some(r) => crop(&shot, r),
                            None => shot.img,
                        };
                        let (w, h) = (img.width(), img.height());
                        let lim = if rec.mp4 { 1920 } else { 960 };
                        let img = if w.max(h) > lim {
                            let k = lim as f32 / w.max(h) as f32;
                            image::imageops::resize(&img, ((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1), image::imageops::FilterType::Triangle)
                        } else {
                            img
                        };
                        if let Some(tx) = &rec.tx {
                            let _ = tx.send((img, now.saturating_duration_since(rec.start).as_secs_f32()));
                        }
                        rec.frames += 1;
                    }
                    Err(e) => {
                        self.status = trf("화면 캡처 실패: {}", &[&e]);
                        rec.end = now;
                    }
                }
                let step = std::time::Duration::from_secs_f32(1.0 / rec.fps as f32);
                rec.next += step;
                if rec.next < now {
                    // If too far behind, restart the schedule from now
                    rec.next = now + step;
                }
            }
            let mut stop = now >= rec.end;
            // Recording indicator: a small window outside (above) the region with a stop button
            let ppp = self.native_ppp.max(0.5);
            let pos = match rec.rect {
                Some(r) if r[1] as f32 / ppp > 40.0 => egui::pos2(r[0] as f32 / ppp, r[1] as f32 / ppp - 38.0),
                Some(r) => egui::pos2(r[0] as f32 / ppp, (r[1] + r[3]) as f32 / ppp + 6.0),
                None => egui::pos2(8.0, 8.0),
            };
            let el = now.saturating_duration_since(rec.start).as_secs_f32();
            let total = rec.end.saturating_duration_since(rec.start).as_secs_f32();
            let b = egui::ViewportBuilder::default()
                .with_title("gif rec")
                .with_decorations(false)
                .with_taskbar(false)
                .with_resizable(false)
                .with_position(pos)
                .with_inner_size([190.0, 32.0])
                .with_window_level(egui::WindowLevel::AlwaysOnTop);
            ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("gif_rec"), b, |ui, _| {
                egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(40, 40, 48)).inner_margin(6)).show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                        let blink = ((el * 2.0) as i32) % 2 == 0;
                        ui.painter().circle_filled(r.center(), 5.0, if blink { Color32::from_rgb(220, 70, 70) } else { Color32::from_rgb(120, 50, 50) });
                        ui.label(RichText::new(format!("{} {:.1} / {:.0}s", if rec.mp4 { "MP4" } else { "GIF" }, el.min(total), total)).color(Color32::WHITE).size(12.5));
                        if ui.button(RichText::new(tr("■ 멈춤")).size(12.0)).clicked() {
                            stop = true;
                        }
                    });
                });
            });
            if stop {
                rec.tx = None; // Tell the worker it is over
                self.status = if rec.mp4 { tr("MP4 만드는 중…") } else { tr("GIF 만드는 중…") }.into();
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            } else {
                let wait = rec.next.saturating_duration_since(Instant::now()).min(std::time::Duration::from_millis(100));
                ctx.request_repaint_after(wait);
            }
            return;
        }
        // All captured: wait for the worker to finish writing, then insert it into the note
        if rec.worker.as_ref().map(|w| w.is_finished()).unwrap_or(true) {
            let rec = self.gif_rec.take().unwrap();
            let res = rec.worker.map(|w| w.join().unwrap_or_else(|_| Err("thread".into()))).unwrap_or_else(|| Err("thread".into()));
            match res {
                Ok(path) => {
                    let (kind, ext) = if rec.mp4 { ("vid", "mp4") } else { ("gif", "gif") };
                    let r = self.place_capture(ctx, rec.target, kind, ext, |to| {
                        std::fs::copy(&path, to).map_err(|e| e.to_string())?;
                        if rec.mp4 {
                            let tf = thumb_file(&to.to_string_lossy());
                            let _ = tf.parent().map(std::fs::create_dir_all);
                            let _ = std::fs::copy(rec_thumb(&path), tf);
                        }
                        Ok(())
                    });
                    let _ = std::fs::remove_file(rec_thumb(&path));
                    let _ = std::fs::remove_file(&path);
                    match r {
                        Ok((label, id)) => {
                            self.status = if rec.mp4 { trf("@{} MP4 ({}장)를 넣었습니다.", &[&label, &rec.frames]) } else { trf("@{} GIF ({}장)를 넣었습니다.", &[&label, &rec.frames]) };
                            if matches!(rec.target, CapTarget::NewIn(_)) {
                                self.selected = Some(id);
                            }
                        }
                        Err(e) => self.status = trf("녹화 저장 실패: {}", &[&e]),
                    }
                    self.touch();
                }
                Err(e) => self.status = trf("녹화 저장 실패: {}", &[&e]),
            }
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    /// Put a captured image (or GIF) into the board's capture collection. If captured while editing, also add an attachment
    /// pointing to the same file at that note's cursor (one file, two references).
    /// File = kind (img, gif, vid) + number + _date_time.ext in the capture folder; write = writes the file there.
    /// Returns (shown name, note that got the image: the edited note, or the capture collection)
    fn place_capture(&mut self, ctx: &egui::Context, target: CapTarget, kind: &str, ext: &str, write: impl FnOnce(&std::path::Path) -> Result<(), String>) -> Result<(String, u64), String> {
        let proj = match target {
            CapTarget::Memo(id) => self.db.memo(id).map(|m| m.project).ok_or_else(|| "memo".to_string())?,
            CapTarget::NewIn(p) => p,
        };
        let bx = self.db.capture_box(proj);
        let m = self.db.memo_mut(bx).ok_or_else(|| "memo".to_string())?;
        let dir = capture_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let box_label = format!("{kind}{}", next_capture_no(&dir, &m.attachments, kind));
        let name = format!("{box_label}_{}.{ext}", Local::now().format("%Y%m%d_%H%M%S"));
        let dest = dir.join(&name);
        write(&dest)?;
        let att = Attachment { label: box_label.clone(), path: dest.to_string_lossy().into(), orig_name: name, linked: false };
        m.attachments.push(att.clone());
        m.updated = Local::now();
        match target {
            CapTarget::Memo(id) if id != bx => {
                let Some(m) = self.db.memo_mut(id) else { return Ok((box_label, bx)) };
                let prefix = if is_image_path(&att.path) { "img" } else { "file" };
                let n = m.attachments.iter().filter_map(|a| a.label.strip_prefix(prefix).and_then(|x| x.parse::<u32>().ok())).max().unwrap_or(0) + 1;
                let label = format!("{prefix}{n}");
                let a = Attachment { label: label.clone(), ..att };
                m.attachments.push(a.clone());
                m.updated = Local::now();
                self.insert_image_tag(ctx, id, &a);
                Ok((label, id))
            }
            _ => Ok((box_label, bx)),
        }
    }

    /// Insert ![label] at the body cursor (or the end)
    fn insert_image_tag(&mut self, ctx: &egui::Context, id: u64, a: &Attachment) {
        let char_limit = self.db.settings.char_limit;
        let te_id = Id::new(("body_te", id));
        let Some(m) = self.db.memo_mut(id) else { return };
        let ins = ref_tag(a);
        let mut st = egui::TextEdit::load_state(ctx, te_id).unwrap_or_default();
        let n = m.body.chars().count();
        let a = st.cursor.char_range().map(|r| r.primary.index.0.min(n)).unwrap_or(n);
        let chars: Vec<char> = m.body.chars().collect();
        let mut nb: String = chars[..a].iter().collect();
        if a > 0 && !chars[a - 1].is_whitespace() {
            nb.push(' ');
        }
        nb.push_str(&ins);
        nb.extend(chars[a..].iter());
        if nb.chars().count() <= char_limit {
            let c = nb.chars().count() - (n - a);
            m.body = nb;
            m.updated = Local::now();
            st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
            st.store(ctx, te_id);
        }
    }
}

/// Marker for the body: images as ![img1] (shown as a small image), others (MP4 etc.) as an @file1 reference
pub fn ref_tag(a: &Attachment) -> String {
    if is_image_path(&a.path) {
        format!("![{}] ", a.label)
    } else {
        format!("@{} ", a.label)
    }
}

/// First-frame image kept next to the temporary recording file
fn rec_thumb(rec: &std::path::Path) -> std::path::PathBuf {
    rec.with_extension("thumb.png")
}

/// Bottom border of a note body: hovering shows a blinking line + round handle (like board windows); drag to change the height.
/// The height while dragging is kept in the temporary value hid. Returns the new height while dragging
fn height_grip(ui: &egui::Ui, box_rect: egui::Rect, key: Id, hid: Id, ph: f32) -> Option<f32> {
    let band = egui::Rect::from_min_max(egui::pos2(box_rect.left(), box_rect.bottom() - 3.0), egui::pos2(box_rect.right(), box_rect.bottom() + 4.0));
    let g = ui.interact(band.intersect(ui.clip_rect()), key, Sense::drag());
    let mut out = None;
    if g.dragged() {
        let nh = (ph + g.drag_delta().y).max(30.0);
        ui.data_mut(|d| d.insert_temp(hid, nh));
        out = Some(nh);
    }
    if g.drag_stopped() {
        ui.data_mut(|d| d.remove::<f32>(hid));
    }
    if g.hovered() || g.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        let t = ui.ctx().input(|i| i.time) as f32;
        let blink = 0.5 - 0.5 * (t / 1.6 * std::f32::consts::TAU).cos();
        let base = Color32::from_rgb(40, 120, 230);
        let pt = ui.painter().with_clip_rect(ui.clip_rect());
        let y = box_rect.bottom();
        pt.hline(box_rect.x_range(), y, Stroke::new(2.5, base.gamma_multiply(0.35 + 0.6 * blink)));
        let a = egui::pos2(box_rect.center().x, y);
        pt.circle_filled(a, 4.0, Color32::from_white_alpha(230));
        pt.circle_stroke(a, 3.6, Stroke::new(3.0, Color32::from_black_alpha(50)));
        pt.circle_stroke(a, 3.6, Stroke::new(1.8, base.lerp_to_gamma(Color32::from_rgb(150, 200, 255), blink)));
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }
    out
}

impl MemoApp {
    /// Change the data folder: copy the current data (with attachments and backups), fix attachment paths and save in the new folder
    fn change_data_dir(&mut self, to: &std::path::Path) {
        let from = data_dir();
        if to == from {
            return;
        }
        if to.join("data.json").exists() {
            self.status = trf("{} 에는 이미 메모 자료(data.json)가 있어 옮기지 않았습니다. 빈 폴더를 고르세요.", &[&to.display()]);
            return;
        }
        if to.starts_with(&from) {
            self.status = tr("지금 저장 폴더 안의 폴더로는 옮길 수 없습니다.").into();
            return;
        }
        let r = (|| -> std::io::Result<()> {
            std::fs::create_dir_all(to)?;
            for sub in ["attachments", "backups", "thumbs"] {
                if from.join(sub).is_dir() {
                    copy_dir(&from.join(sub), &to.join(sub))?;
                }
            }
            Ok(())
        })();
        if let Err(e) = r {
            self.status = trf("저장 폴더를 옮기지 못했습니다: {}", &[&e]);
            return;
        }
        self.db.rebase_attachments(Some(&from), to);
        if let Err(e) = set_data_dir(to) {
            self.status = trf("저장 폴더를 옮기지 못했습니다: {}", &[&e]);
            return;
        }
        match self.db.save() {
            Ok(()) => self.status = trf("저장 폴더를 {} 로 옮겼습니다. 예전 폴더({})의 파일은 그대로 있습니다.", &[&to.display(), &from.display()]),
            Err(e) => self.status = trf("저장 실패: {}", &[&e]),
        }
    }
}
