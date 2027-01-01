//! Data model and storage (JSON file)
use crate::i18n::{tr, trf};
use chrono::{DateTime, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ViewMode {
    /// Show everything (same as pinned: body shown at the height set with the mouse)
    Full,
    /// One line + expand on hover
    #[default]
    Hover,
    /// One line only
    Line,
    /// One letter + lock (must be unlocked to read)
    Locked,
}

impl ViewMode {
    /// Since v0.6 only expanded/folded are used (Hover and Locked remain to read old files)
    pub const ALL: [ViewMode; 2] = [ViewMode::Full, ViewMode::Line];
    pub fn label(self) -> &'static str {
        match self {
            ViewMode::Full => crate::i18n::tr("펼침 (내용 보임)"),
            ViewMode::Line => crate::i18n::tr("접힘 (제목만)"),
            ViewMode::Hover => crate::i18n::tr("접힘 (제목만)"),
            ViewMode::Locked => crate::i18n::tr("접힘 (제목만)"),
        }
    }
}

/// Body input format
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ListStyle {
    #[default]
    Plain,
    Bullet,
    Number,
}

impl ListStyle {
    pub const ALL: [ListStyle; 3] = [ListStyle::Plain, ListStyle::Bullet, ListStyle::Number];
    pub fn label(self) -> &'static str {
        match self {
            ListStyle::Plain => crate::i18n::tr("일반 글"),
            ListStyle::Bullet => crate::i18n::tr("목록 ( - )"),
            ListStyle::Number => crate::i18n::tr("번호 목록 ( 1. )"),
        }
    }
}

/// Level of the note windows
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum NoteLevel {
    /// Attached to the desktop (below other windows)
    #[default]
    Desktop,
    Normal,
    Top,
}

impl NoteLevel {
    pub const ALL: [NoteLevel; 3] = [NoteLevel::Desktop, NoteLevel::Normal, NoteLevel::Top];
    pub fn label(self) -> &'static str {
        match self {
            NoteLevel::Desktop => crate::i18n::tr("바탕화면에 붙이기 (다른 창 아래)"),
            NoteLevel::Normal => crate::i18n::tr("보통 창처럼"),
            NoteLevel::Top => crate::i18n::tr("항상 위"),
        }
    }
}

/// Password hash (light protection; the body itself is not encrypted)
pub fn pw_hash(pw: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in "linkmemo:".bytes().chain(pw.bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Attachment {
    pub label: String,     // e.g. img1, file2  (referenced as @img1 in the body)
    pub path: String,      // Path of the stored copy
    pub orig_name: String, // Original file name
    /// true = only points to the original file (drag and drop). The original stays even if the note is deleted
    #[serde(default)]
    pub linked: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Memo {
    pub id: u64,
    pub project: u64,
    pub parent: Option<u64>,
    pub order: i64,
    pub title: String,
    pub body: String,
    #[serde(default = "yes")]
    pub visible: bool,
    pub mode: ViewMode,
    #[serde(default = "default_pin_h")]
    pub pin_height: f32,
    #[serde(default)]
    pub text_color: usize,
    #[serde(default = "default_font_idx")]
    pub font_size: usize,
    #[serde(default)]
    pub bg_color: usize, // 0 = follow the group color
    /// Custom background color from the rainbow button (used instead of bg_color if set)
    #[serde(default)]
    pub bg_custom: Option<[u8; 3]>,
    #[serde(default)]
    pub group: Option<u64>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    pub created: DateTime<Local>,
    pub updated: DateTime<Local>,
    /// Date used in the timeline (default: creation date; can be changed)
    pub date: NaiveDate,
    #[serde(default)]
    pub trashed: Option<DateTime<Local>>,
    /// Hide the title bar (only the body of an expanded note is shown; hovering the top strip shows it briefly)
    #[serde(default)]
    pub hide_title: bool,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub list_style: ListStyle,
    /// Per-note lock password (hash)
    #[serde(default)]
    pub lock_pw: Option<String>,
    /// Per-character body styles (empty = all default)
    #[serde(default)]
    pub styles: Vec<crate::richtext::Run>,
    /// Folded into a bottom tag (tags line up at the bottom of the board; double click puts it back)
    #[serde(default)]
    pub docked: bool,
    /// Font index (FONT_CHOICES). None = default font from the settings
    #[serde(default)]
    pub font: Option<u8>,
    /// Markdown view: styles # headings, **bold**, *italic*, `code`, > quotes etc. in place
    #[serde(default)]
    pub markdown: bool,
    /// Character position to show when viewing (last edit cursor or saved scroll position)
    #[serde(default)]
    pub anchor: Option<u32>,
    /// Order among the bottom tags (changed by dragging). None = follow the note order
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dock_order: Option<i64>,
    /// The board's 'capture collection' note (one per board, cannot be deleted, hidden when empty)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub capture_box: bool,
}

impl Memo {
    /// Nothing written and nothing attached (a lone list marker does not count as text)
    pub fn is_blank(&self) -> bool {
        self.title.trim().is_empty() && self.attachments.is_empty() && self.body.lines().all(|l| crate::listedit::strip_marker(&format!("{l} ")).trim().is_empty())
    }

    /// Default style of characters without their own (text color, size)
    /// Remove the image placeholder ![label] from the body (and adjust the styles)
    pub fn strip_image_tag(&mut self, label: &str) {
        let tag = format!("![{label}]");
        let at = format!("@{label}");
        if !self.body.contains(&tag) && !self.body.contains(&at) {
            return;
        }
        let old = self.body.clone();
        let mut new = old.replace(&format!("{tag} "), "").replace(&tag, "");
        // @label references too (only as a whole word: deleting @file1 keeps @file10)
        let mut out = String::with_capacity(new.len());
        let mut rest = new.as_str();
        while let Some(k) = rest.find(&at) {
            let after = &rest[k + at.len()..];
            let next = after.chars().next();
            if next.map(|c| c.is_alphanumeric() || c == '_').unwrap_or(false) {
                out.push_str(&rest[..k + at.len()]);
                rest = after;
                continue;
            }
            out.push_str(&rest[..k]);
            rest = after.strip_prefix(' ').unwrap_or(after);
        }
        out.push_str(rest);
        new = out;
        let base = self.base_style();
        let mut st = crate::richtext::expand(&self.styles, old.chars().count(), base);
        crate::richtext::sync(&old, &new, &mut st, None, base);
        self.styles = crate::richtext::compress(&st, base);
        self.body = new;
    }

    /// Whether this is a capture collection without captures, which must not be shown on the board
    pub fn empty_capture_box(&self) -> bool {
        self.capture_box && self.attachments.is_empty()
    }

    pub fn base_style(&self) -> crate::richtext::St {
        (self.text_color.min(TEXT_COLORS.len() - 1) as u8, self.font_size.min(FONT_SIZES.len() - 1) as u8, 0)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Group {
    pub id: u64,
    pub name: String,
    pub color: usize,
    #[serde(default)]
    pub start: Option<NaiveDate>,
    #[serde(default)]
    pub end: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Section {
    pub start: NaiveDate,
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub order: i64,
    #[serde(default = "yes")]
    pub visible: bool,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub groups: Vec<Group>,
    #[serde(default)]
    pub sections: Vec<Section>,
    #[serde(default)]
    pub trashed: Option<DateTime<Local>>,
    /// Sticker window color (index into NOTE_COLORS)
    #[serde(default)]
    pub color: usize,
    /// Custom color from the rainbow button (used instead of color if set)
    #[serde(default)]
    pub custom_color: Option<[u8; 3]>,
    /// Sticker window position/size (when expanded)
    #[serde(default)]
    pub pos: Option<[f32; 2]>,
    #[serde(default)]
    pub size: Option<[f32; 2]>,
    /// Window opacity (0.1 - 1.0)
    #[serde(default = "full_opacity")]
    pub opacity: f32,
    /// Keep this board window above others (per board)
    #[serde(default)]
    pub always_top: bool,
    /// Hide the title bar (hovering the top edge shows it briefly)
    #[serde(default)]
    pub hide_title: bool,
    /// Bottom tag row folded away
    #[serde(default)]
    pub dock_hidden: bool,
}

fn full_opacity() -> f32 {
    1.0
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Settings {
    pub char_limit: usize,
    pub close_to_tray: bool,
    pub always_on_top: bool,
    pub default_mode: ViewMode,
    pub zoom: f32,
    #[serde(default)]
    pub note_level: NoteLevel,
    /// Master password (hash)
    #[serde(default)]
    pub master_pw: Option<String>,
    /// Apply the master password to all locked notes
    #[serde(default)]
    pub lock_all_with_master: bool,
    /// Last chosen board opacity (inherited by new boards)
    #[serde(default)]
    pub last_opacity: Option<f32>,
    /// UI language code, e.g. "ko" or "en"
    #[serde(default = "default_lang")]
    pub lang: String,
    /// Snap board windows magnetically to screen edges and other boards when moving
    #[serde(default = "yes")]
    pub snap: bool,
    /// Last captured area (for capturing it again)
    #[serde(default)]
    pub last_capture: Option<CaptureSpec>,
    /// Screen capture area: 0 = whole screen, 1 = pick a rectangle, 2 = last area, 3 = pick a window
    #[serde(default = "one")]
    pub capture_area: u8,
    /// Screen capture delay (seconds)
    #[serde(default)]
    pub capture_delay: u32,
    /// GIF recording settings
    #[serde(default)]
    pub gif: GifSpec,
    /// Default font index (0 = monospace)
    #[serde(default)]
    pub default_font: u8,
    /// Shift+Enter in a list starts a new item like Enter (if on, there is no line break within an item)
    #[serde(default = "yes")]
    pub shift_enter_item: bool,
    /// Last size of the help, manager, note settings and big editor windows (window name → [width, height])
    #[serde(default)]
    pub win_sizes: std::collections::BTreeMap<String, [f32; 2]>,
}

/// GIF recording settings: region (0 = whole screen, 1 = pick a rectangle, 2 = last region), frames per second, length (s)
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct GifSpec {
    pub area: u8,
    pub fps: u32,
    pub secs: u32,
    /// Last recorded rectangle (screen coordinates, physical pixels)
    #[serde(default)]
    pub last_rect: Option<[i32; 4]>,
    /// true = MP4(H.264), false = GIF
    #[serde(default)]
    pub mp4: bool,
}

impl Default for GifSpec {
    fn default() -> Self {
        GifSpec { area: 1, fps: 10, secs: 5, last_rect: None, mp4: false }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct CaptureSpec {
    /// true = rectangle, false = whole screen
    pub region: bool,
    /// Rectangle (screen coordinates, physical pixels): x, y, width, height
    pub rect: [i32; 4],
    /// Delay in seconds
    pub delay: u32,
}

fn one() -> u8 {
    1
}

/// Language of data files written before the language setting existed (the app was Korean only then).
/// New users start in English, see Settings::default
fn default_lang() -> String {
    "ko".into()
}

/// Settings of data files that have no settings at all
fn old_settings() -> Settings {
    Settings { lang: default_lang(), ..Default::default() }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            // About 5 pages, at roughly 2,000 characters per A4 page
            char_limit: 10_000,
            close_to_tray: true,
            always_on_top: false,
            default_mode: ViewMode::Line,
            zoom: 1.0,
            note_level: NoteLevel::Desktop,
            master_pw: None,
            lock_all_with_master: false,
            last_opacity: None,
            lang: "en".into(),
            snap: true,
            last_capture: None,
            capture_area: 1,
            capture_delay: 0,
            gif: GifSpec::default(),
            default_font: 0,
            shift_enter_item: true,
            win_sizes: Default::default(),
        }
    }
}

/// Data file format version. Raised on every format change; old files are migrated on load
pub const DATA_VERSION: u32 = 5;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Db {
    /// Data file format version (absent up to v0.3 = 1)
    #[serde(default)]
    pub version: u32,
    pub next_id: u64,
    pub projects: Vec<Project>,
    pub memos: Vec<Memo>,
    #[serde(default = "old_settings")]
    pub settings: Settings,
    /// Something to tell the user after loading (e.g. restored from a backup). Not saved
    #[serde(skip)]
    pub load_notice: Option<String>,
}

fn yes() -> bool {
    true
}
fn default_pin_h() -> f32 {
    120.0
}
fn default_font_idx() -> usize {
    1
}

// ---------- Color/size choices ----------
pub const TEXT_COLORS: [(&str, [u8; 3]); 6] = [
    ("기본", [30, 30, 30]),
    ("빨강", [200, 40, 40]),
    ("파랑", [30, 80, 200]),
    ("초록", [20, 130, 60]),
    ("주황", [210, 110, 0]),
    ("보라", [120, 50, 170]),
];
pub const FONT_SIZES: [(&str, f32); 4] = [("작게", 12.0), ("보통", 14.0), ("크게", 17.0), ("아주 크게", 21.0)];
/// Index 0 is 'automatic (group color)'
/// (only append: stored indices must not change)
pub const BG_COLORS: [(&str, [u8; 3]); 19] = [
    ("자동", [255, 255, 255]),
    ("노랑", [255, 244, 168]),
    ("분홍", [255, 214, 224]),
    ("하늘", [208, 232, 255]),
    ("민트", [206, 244, 222]),
    ("라벤더", [228, 218, 255]),
    ("살구", [255, 224, 196]),
    ("회색", [230, 230, 230]),
    ("흰색", [255, 255, 255]),
    ("연노랑", [255, 250, 214]),
    ("연주황", [255, 236, 200]),
    ("코랄", [255, 216, 208]),
    ("연분홍", [255, 232, 240]),
    ("연보라", [240, 232, 255]),
    ("연하늘", [228, 242, 255]),
    ("연청록", [208, 240, 240]),
    ("연두", [228, 246, 204]),
    ("라임", [240, 250, 200]),
    ("베이지", [246, 238, 222]),
];
/// Board sticker window colors
/// (only append: stored indices must not change)
pub const NOTE_COLORS: [(&str, [u8; 3]); 16] = [
    ("노랑", [255, 242, 171]),
    ("초록", [214, 242, 200]),
    ("분홍", [255, 218, 232]),
    ("보라", [230, 216, 250]),
    ("파랑", [208, 230, 252]),
    ("회색", [236, 236, 236]),
    ("살구", [255, 226, 204]),
    ("민트", [208, 244, 230]),
    ("하늘", [214, 240, 250]),
    ("라임", [234, 246, 196]),
    ("연주황", [255, 234, 190]),
    ("라벤더", [236, 226, 255]),
    ("코랄", [255, 214, 206]),
    ("연청록", [206, 236, 236]),
    ("베이지", [245, 236, 220]),
    ("흰색", [252, 252, 252]),
];
pub const GROUP_COLORS: [(&str, [u8; 3]); 6] = [
    ("연노랑", [255, 249, 214]),
    ("연하늘", [226, 240, 255]),
    ("연분홍", [255, 230, 236]),
    ("연민트", [224, 248, 234]),
    ("연보라", [238, 232, 255]),
    ("연살구", [255, 238, 222]),
];

/// Delete a note's attachment folder if it is empty
pub fn remove_empty_att_dir(memo_id: u64) {
    let d = data_dir().join("attachments").join(memo_id.to_string());
    let _ = std::fs::remove_dir(d); // Only succeeds when empty
}

/// Folder for capture collection files (shared by all boards)
pub fn capture_dir() -> PathBuf {
    data_dir().join("attachments").join("capture")
}

/// Thumbnail file of a video (the first frame, saved while recording)
pub fn thumb_file(path: &str) -> PathBuf {
    let name = std::path::Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    data_dir().join("thumbs").join(format!("{name}.png"))
}

/// Delete an attachment file created by a note (and its thumbnail). Already missing counts as deleted
pub fn remove_att_file(path: &str) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let _ = std::fs::remove_file(thumb_file(path));
    crate::capbox::forget(path);
    crate::app::forget_image(path);
    Ok(())
}

/// Next number for a capture file: highest among the files in the folder and this note's attachment names, plus 1
/// (kind = "img", "gif", "vid")
pub fn next_capture_no(dir: &std::path::Path, atts: &[Attachment], kind: &str) -> u32 {
    let num = |s: &str| -> Option<u32> {
        let d: String = s.strip_prefix(kind)?.chars().take_while(|c| c.is_ascii_digit()).collect();
        d.parse().ok()
    };
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| num(&e.file_name().to_string_lossy())).max();
    let labels = atts.iter().filter_map(|a| num(&a.label)).max();
    files.max(labels).unwrap_or(0) + 1
}

/// Clean up empty folders inside the attachment folder (at startup)
pub fn clean_empty_att_dirs() {
    if let Ok(rd) = std::fs::read_dir(data_dir().join("attachments")) {
        for e in rd.flatten() {
            if e.path().is_dir() {
                let _ = std::fs::remove_dir(e.path());
            }
        }
    }
}

/// Default data folder (Windows: %APPDATA%\matdol-memo, Linux: ~/.local/share/matdol-memo).
/// If another folder is chosen, its path is written to location.txt here
pub fn home_dir() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("matdol-memo")
}

static DATA_DIR: std::sync::RwLock<Option<PathBuf>> = std::sync::RwLock::new(None);

/// The data folder in use
pub fn data_dir() -> PathBuf {
    if let Some(d) = DATA_DIR.read().ok().and_then(|g| g.clone()) {
        return d;
    }
    let home = home_dir();
    let d = std::fs::read_to_string(home.join("location.txt"))
        .ok()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .map(PathBuf::from)
        .unwrap_or(home);
    if let Ok(mut g) = DATA_DIR.write() {
        *g = Some(d.clone());
    }
    d
}

/// Change the data folder (recorded in location.txt; the record is removed for the default folder)
pub fn set_data_dir(d: &std::path::Path) -> std::io::Result<()> {
    let home = home_dir();
    std::fs::create_dir_all(&home)?;
    if d == home {
        let _ = std::fs::remove_file(home.join("location.txt"));
    } else {
        std::fs::write(home.join("location.txt"), d.to_string_lossy().as_bytes())?;
    }
    if let Ok(mut g) = DATA_DIR.write() {
        *g = Some(d.to_path_buf());
    }
    Ok(())
}

/// Copy a whole folder (existing files are not overwritten)
pub fn copy_dir(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let src = e.path();
        let dst = to.join(e.file_name());
        if src.is_dir() {
            copy_dir(&src, &dst)?;
        } else if !dst.exists() {
            std::fs::copy(&src, &dst)?;
        }
    }
    Ok(())
}

/// Another program (antivirus, sync) may hold the file briefly, so retry reading a few times
fn read_patiently(p: &std::path::Path) -> std::io::Result<Vec<u8>> {
    let mut n = 0;
    loop {
        match std::fs::read(p) {
            Ok(b) => return Ok(b),
            Err(e) if n >= 6 || (e.kind() == std::io::ErrorKind::NotFound && data_dir() == home_dir()) => return Err(e),
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(300)),
        }
        n += 1;
    }
}

fn parse(b: &[u8]) -> Option<Db> {
    serde_json::from_slice::<Db>(b).map_err(|e| eprintln!("could not read data.json: {e}")).ok()
}

/// The most recent readable backup and its file name
fn latest_backup(dir: &std::path::Path) -> Option<(Db, String)> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).filter(|p| p.extension().map(|e| e == "json").unwrap_or(false)).collect();
    files.sort();
    files.into_iter().rev().find_map(|p| {
        let db = parse(&std::fs::read(&p).ok()?)?;
        Some((db, p.file_name()?.to_string_lossy().to_string()))
    })
}

impl Db {
    pub fn path() -> PathBuf {
        data_dir().join("data.json")
    }

    /// Adjust attachment paths to the current data folder: copies made by a note (not links) under from move to under to;
    /// if the file is still missing, look in attachments/<note id>/<file name> of the current folder
    pub fn rebase_attachments(&mut self, from: Option<&std::path::Path>, to: &std::path::Path) -> bool {
        let mut changed = false;
        let att = to.join("attachments");
        for m in self.memos.iter_mut() {
            for a in m.attachments.iter_mut().filter(|a| !a.linked) {
                let p = PathBuf::from(&a.path);
                if let Some(rest) = from.and_then(|f| p.strip_prefix(f).ok()) {
                    let np = to.join(rest);
                    a.path = np.to_string_lossy().into();
                    changed = true;
                    continue;
                }
                if !p.exists() {
                    if let Some(name) = p.file_name() {
                        // Capture files live in the capture folder since v0.35 (when an old backup is restored)
                        if let Some(np) = [m.id.to_string().as_str(), "capture"].iter().map(|d| att.join(d).join(name)).find(|p| p.exists()) {
                            a.path = np.to_string_lossy().into();
                            changed = true;
                        }
                    }
                }
            }
        }
        changed
    }

    /// Read the data file. If there is none (first run), start with samples.
    /// If the file exists but cannot be read: Err. Starting with samples would later overwrite the real notes, so the caller must ask
    pub fn load() -> Result<Db, String> {
        let p = Self::path();
        let text = match read_patiently(&p) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && data_dir() == home_dir() => {
                let mut db = Db { next_id: 1, version: DATA_VERSION, ..Default::default() };
                db.seed();
                return Ok(db);
            }
            // Also when a separately chosen data folder (USB, network ...) is not connected yet
            Err(e) => return Err(format!("{}\n{e}", p.display())),
        };
        let mut notice = None;
        let mut db = match parse(&text) {
            Some(db) => db,
            None => {
                // A broken file is kept next to it, not deleted, and the most recent backup is used
                let keep = p.with_file_name(format!("data.broken-{}.json", Local::now().format("%Y%m%d_%H%M%S")));
                std::fs::copy(&p, &keep).map_err(|e| format!("{}\n{e}", keep.display()))?;
                match latest_backup(&data_dir().join("backups")) {
                    Some((db, name)) => {
                        crate::i18n::set_lang(&db.settings.lang);
                        notice = Some(trf("메모 파일이 망가져 있어서 백업({})으로 되살렸습니다. 망가진 파일은 {} 에 보관했습니다.", &[&name, &keep.display()]));
                        db
                    }
                    None => {
                        notice = Some(trf("메모 파일이 망가져 있고 백업이 없어서 새로 시작합니다. 망가진 파일은 {} 에 보관했습니다.", &[&keep.display()]));
                        let mut db = Db { next_id: 1, version: DATA_VERSION, ..Default::default() };
                        db.seed();
                        db
                    }
                }
            }
        };
        let restored = notice.is_some();
        db.load_notice = notice;
        if db.rebase_attachments(None, &data_dir()) || restored {
            let _ = db.save();
        }
        clean_empty_att_dirs();
        Self::daily_backup(&p);
        if db.version < DATA_VERSION {
            // Keep the original as is before migrating
            let _ = std::fs::copy(&p, p.with_file_name(format!("data.v{}.backup.json", db.version.max(1))));
            db.migrate();
            let _ = db.save();
        }
        Ok(db)
    }

    /// Migrate data in an old format to the current one (old data is not deleted)
    fn migrate(&mut self) {
        if self.version < 2 {
            // v0.3 "- " lists → automatic bullets
            for m in self.memos.iter_mut() {
                if m.list_style == ListStyle::Bullet {
                    m.body = crate::listedit::migrate_dashes(&m.body);
                }
            }
        }
        if self.version < 3 {
            // v0.6: locked / expand on hover → folded (content unchanged; the password field is kept)
            for m in self.memos.iter_mut() {
                if matches!(m.mode, ViewMode::Hover | ViewMode::Locked) {
                    m.mode = ViewMode::Line;
                }
            }
            if matches!(self.settings.default_mode, ViewMode::Hover | ViewMode::Locked) {
                self.settings.default_mode = ViewMode::Line;
            }
        }
        if self.version < 4 {
            // v0.20: attachment names from the Korean or ImageN form → imgN, FileN → fileN (with @references and ![images] in the body)
            for m in self.memos.iter_mut() {
                rename_labels_v4(m);
            }
        }
        if self.version < 5 {
            // v0.35: capture collection files move from numbered folders to the capture folder; image markers leave the body
            self.move_captures_v5(&data_dir().join("attachments"));
        }
        self.version = DATA_VERSION;
    }

    /// Move the files of att/<capture collection id>/ to att/capture/ and fix the paths of every note pointing to them.
    /// Only image/file markers are removed from the body; any handwritten text moves to a new note right after it
    pub fn move_captures_v5(&mut self, att: &std::path::Path) {
        let boxes: Vec<u64> = self.memos.iter().filter(|m| m.capture_box).map(|m| m.id).collect();
        let dir = att.join("capture");
        for id in boxes {
            let old_dir = att.join(id.to_string());
            let list = self.memo(id).map(|m| m.attachments.clone()).unwrap_or_default();
            for a in &list {
                let src = PathBuf::from(&a.path);
                if !a.linked && src.parent() == Some(old_dir.as_path()) && src.is_file() && std::fs::create_dir_all(&dir).is_ok() {
                    let name = src.file_name().unwrap().to_string_lossy().to_string();
                    let mut dest = dir.join(&name);
                    let mut k = 2;
                    while dest.exists() {
                        dest = dir.join(format!("{k}_{name}"));
                        k += 1;
                    }
                    // If a file cannot be moved (in use etc.), keep pointing to the old place
                    if std::fs::rename(&src, &dest).is_ok() {
                        let np: String = dest.to_string_lossy().into();
                        for x in self.memos.iter_mut().flat_map(|m| m.attachments.iter_mut()).filter(|x| x.path == a.path) {
                            x.path = np.clone();
                        }
                    }
                }
                if let Some(m) = self.memo_mut(id) {
                    m.strip_image_tag(&a.label);
                }
            }
            let _ = std::fs::remove_dir(&old_dir); // Only when empty
            let Some(b) = self.memo(id).cloned() else { continue };
            if !b.body.trim().is_empty() {
                let nid = self.add_memo(b.project, b.parent);
                for m in self.memos.iter_mut().filter(|m| m.project == b.project && m.parent == b.parent && m.order > b.order) {
                    m.order += 1;
                }
                // Drop blank lines left at both ends after removing image markers (and adjust style positions)
                let text = b.body.trim().to_string();
                let base = b.base_style();
                let mut st = crate::richtext::expand(&b.styles, b.body.chars().count(), base);
                crate::richtext::sync(&b.body, &text, &mut st, None, base);
                if let Some(m) = self.memo_mut(nid) {
                    m.title = tr("캡처 모음에 적어 둔 글").into();
                    m.order = b.order + 1;
                    m.mode = ViewMode::Full;
                    m.styles = crate::richtext::compress(&st, base);
                    m.body = text;
                    m.text_color = b.text_color;
                    m.font_size = b.font_size;
                    m.font = b.font;
                    m.markdown = b.markdown;
                    m.group = b.group;
                    m.trashed = b.trashed;
                }
            }
            if let Some(m) = self.memo_mut(id) {
                m.body.clear();
                m.styles.clear();
                m.anchor = None;
            }
        }
    }

    /// Delete all files of the capture collection (files linked from outside are only unlinked), with references from other notes.
    /// Files in use by other programs stay in the list. Returns (deleted, remaining)
    pub fn clear_capture_box(&mut self, id: u64) -> (usize, usize) {
        let Some(m) = self.memo(id).filter(|m| m.capture_box) else { return (0, 0) };
        let mut done = 0;
        for a in m.attachments.clone() {
            if a.linked {
                if let Some(m) = self.memo_mut(id) {
                    m.attachments.retain(|x| x.label != a.label);
                }
            } else if remove_att_file(&a.path).is_ok() {
                self.drop_refs(&a.path);
            } else {
                continue;
            }
            done += 1;
        }
        let _ = std::fs::remove_dir(capture_dir()); // Only when empty
        remove_empty_att_dir(id);
        (done, self.memo(id).map(|m| m.attachments.len()).unwrap_or(0))
    }

    /// Automatic backup once a day (last 14 kept)
    fn daily_backup(p: &std::path::Path) {
        let dir = data_dir().join("backups");
        if std::fs::create_dir_all(&dir).is_err() {
            return;
        }
        let name = format!("data-{}.json", Local::now().format("%Y%m%d"));
        let dest = dir.join(&name);
        if !dest.exists() {
            let _ = std::fs::copy(p, &dest);
        }
        if let Ok(rd) = std::fs::read_dir(&dir) {
            let mut files: Vec<_> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().map(|e| e == "json").unwrap_or(false)).collect();
            files.sort();
            while files.len() > 14 {
                let _ = std::fs::remove_file(files.remove(0));
            }
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        let p = Self::path();
        std::fs::create_dir_all(p.parent().unwrap())?;
        let tmp = p.with_extension("json.tmp");
        {
            use std::io::Write;
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(&serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?)?;
            // Replace only after everything is on disk (so a power cut does not leave an empty file)
            f.sync_all()?;
        }
        std::fs::rename(&tmp, &p)
    }

    pub fn new_id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }

    /// Samples shown on first run
    fn seed(&mut self) {
        let p = self.add_project(tr("예시 메모판"));
        let g1 = self.add_group(p, tr("기획"));
        let g2 = self.add_group(p, tr("개발"));
        let a = self.add_memo(p, None);
        self.memo_mut(a).map(|m| {
            m.title = tr("1단계: 아이디어").into();
            m.body = tr("메모를 우클릭하면 하위 메모 추가, 보기 모드 변경, 삭제 등을 할 수 있습니다.\n본문을 누르면 그 자리에서 바로 편집합니다. 제목줄을 끌면 순서를 바꿉니다.\n창의 빈 곳이나 제목줄을 우클릭하면 메모판 메뉴가 나옵니다.").into();
            m.group = Some(g1);
            m.mode = ViewMode::Full;
        });
        let b = self.add_memo(p, Some(a));
        self.memo_mut(b).map(|m| {
            m.body = tr("제목 없이 쓴 메모는 첫 줄 몇 단어가 제목처럼 보입니다").into();
            m.group = Some(g1);
        });
        let c = self.add_memo(p, Some(a));
        self.memo_mut(c).map(|m| {
            m.title = tr("2단계: 구현").into();
            m.body = tr("첨부 파일은 본문에서 @file1 처럼 인용합니다.").into();
            m.group = Some(g2);
            m.mode = ViewMode::Line;
        });
        let d = self.add_memo(p, Some(c));
        self.memo_mut(d).map(|m| {
            m.title = tr("접힌 메모").into();
            m.body = tr("왼쪽 ▶ 에 마우스를 올리면 내용 일부가 보이고, 누르면 펼쳐집니다.").into();
            m.group = Some(g2);
            m.mode = ViewMode::Line;
        });
    }

    pub fn add_project(&mut self, name: &str) -> u64 {
        let id = self.new_id();
        let order = self.projects.iter().map(|p| p.order).max().unwrap_or(0) + 1;
        self.projects.push(Project {
            id,
            name: name.into(),
            order,
            visible: true,
            collapsed: false,
            groups: vec![],
            sections: vec![],
            trashed: None,
            color: (self.projects.len()) % NOTE_COLORS.len(),
            custom_color: None,
            pos: None,
            size: None,
            // Default opacity of a new board: 80%
            opacity: 0.8,
            always_top: false,
            hide_title: false,
            dock_hidden: false,
        });
        id
    }

    pub fn add_group(&mut self, project: u64, name: &str) -> u64 {
        let id = self.new_id();
        if let Some(p) = self.project_mut(project) {
            let color = p.groups.len() % GROUP_COLORS.len();
            p.groups.push(Group { id, name: name.into(), color, start: None, end: None });
        }
        id
    }

    pub fn add_memo(&mut self, project: u64, parent: Option<u64>) -> u64 {
        let id = self.new_id();
        let order = self
            .memos
            .iter()
            .filter(|m| m.project == project && m.parent == parent)
            .map(|m| m.order)
            .max()
            .unwrap_or(0)
            + 1;
        let group = parent.and_then(|p| self.memo(p)).and_then(|m| m.group);
        let now = Local::now();
        self.memos.push(Memo {
            id,
            project,
            parent,
            order,
            title: String::new(),
            body: String::new(),
            visible: true,
            mode: self.settings.default_mode,
            pin_height: default_pin_h(),
            text_color: 0,
            font_size: 1,
            bg_color: 0,
            bg_custom: None,
            group,
            attachments: vec![],
            created: now,
            updated: now,
            date: now.date_naive(),
            trashed: None,
            collapsed: false,
            hide_title: false,
            list_style: ListStyle::Plain,
            lock_pw: None,
            styles: vec![],
            docked: false,
            font: None,
            markdown: false,
            anchor: None,
            dock_order: None,
            capture_box: false,
        });
        id
    }

    pub fn memo(&self, id: u64) -> Option<&Memo> {
        self.memos.iter().find(|m| m.id == id)
    }
    pub fn memo_mut(&mut self, id: u64) -> Option<&mut Memo> {
        self.memos.iter_mut().find(|m| m.id == id)
    }
    pub fn project(&self, id: u64) -> Option<&Project> {
        self.projects.iter().find(|p| p.id == id)
    }
    pub fn project_mut(&mut self, id: u64) -> Option<&mut Project> {
        self.projects.iter_mut().find(|p| p.id == id)
    }

    /// Children not in the trash, in order
    pub fn children(&self, project: u64, parent: Option<u64>) -> Vec<u64> {
        let mut v: Vec<&Memo> = self
            .memos
            .iter()
            .filter(|m| m.project == project && m.parent == parent && m.trashed.is_none())
            .collect();
        v.sort_by_key(|m| m.order);
        v.into_iter().map(|m| m.id).collect()
    }

    /// All note ids in the order shown on the board (top to bottom, children included, trash excluded)
    pub fn display_order(&self, project: u64) -> Vec<u64> {
        fn walk(db: &Db, project: u64, parent: Option<u64>, out: &mut Vec<u64>) {
            for c in db.children(project, parent) {
                out.push(c);
                walk(db, project, Some(c), out);
            }
        }
        let mut out = vec![];
        walk(self, project, None, &mut out);
        out
    }

    /// Notes to show: display_order without capture collections that have no captures yet
    pub fn shown_order(&self, project: u64) -> Vec<u64> {
        let mut v = self.display_order(project);
        v.retain(|id| !self.hidden_box(*id));
        v
    }

    /// A capture collection with neither captures nor children (not shown)
    pub fn hidden_box(&self, id: u64) -> bool {
        self.memo(id).map(|m| m.empty_capture_box() && self.children(m.project, Some(id)).is_empty()).unwrap_or(false)
    }

    /// Order value after the last sibling
    pub fn next_order(&self, project: u64, parent: Option<u64>) -> i64 {
        self.memos.iter().filter(|m| m.project == project && m.parent == parent).map(|m| m.order).max().unwrap_or(0) + 1
    }

    /// Whether all ancestors are alive (if any is in the trash or gone, this note is not visible)
    fn ancestors_alive(&self, id: u64) -> bool {
        let mut cur = self.memo(id).and_then(|m| m.parent);
        while let Some(p) = cur {
            match self.memo(p) {
                Some(m) if m.trashed.is_none() => cur = m.parent,
                _ => return false,
            }
        }
        true
    }

    /// Ids of itself and all descendants
    pub fn subtree(&self, id: u64) -> Vec<u64> {
        let mut out = vec![id];
        let mut i = 0;
        while i < out.len() {
            let cur = out[i];
            out.extend(self.memos.iter().filter(|m| m.parent == Some(cur)).map(|m| m.id));
            i += 1;
        }
        out
    }

    /// Tag order to use in another board (after that board's tags)
    fn next_dock_order(&self, project: u64) -> i64 {
        self.memos.iter().filter(|m| m.project == project && m.docked).filter_map(|m| m.dock_order).max().map(|x| x + 1).unwrap_or(1_000_000)
    }

    /// Move a note (with all children) to the bottom of another board. Groups are per board, so the group is cleared
    pub fn move_to_project(&mut self, id: u64, target: u64) -> bool {
        let Some(m) = self.memo(id) else { return false };
        if m.capture_box || m.project == target || self.project(target).is_none() {
            return false;
        }
        let ids = self.subtree(id);
        let order = self.memos.iter().filter(|x| x.project == target && x.parent.is_none()).map(|x| x.order).max().unwrap_or(0) + 1;
        let mut dock = self.next_dock_order(target);
        let groups: Vec<u64> = self.project(target).map(|p| p.groups.iter().map(|g| g.id).collect()).unwrap_or_default();
        for m in self.memos.iter_mut().filter(|m| ids.contains(&m.id)) {
            m.project = target;
            if m.id == id {
                m.parent = None;
                m.order = order;
            }
            if m.group.map(|g| !groups.contains(&g)).unwrap_or(false) {
                m.group = None;
            }
            if m.docked {
                m.dock_order = Some(dock);
                dock += 1;
            }
            m.updated = Local::now();
        }
        true
    }

    /// Copy a note to the bottom of another board (or the same one). with_children = children too (except those in the trash).
    /// Attachment files are copied to the new note's folder (so the copy survives the original). Dropped, linked files are copied as links only.
    /// Returns the new note id
    pub fn copy_to_project(&mut self, id: u64, target: u64, with_children: bool) -> Option<u64> {
        let from = self.memo(id)?.project;
        self.project(target)?;
        let ids: Vec<u64> = if with_children {
            // Skip notes in the trash together with their children
            let mut v = vec![id];
            let mut i = 0;
            while i < v.len() {
                v.extend(self.children(from, Some(v[i])));
                i += 1;
            }
            v
        } else {
            vec![id]
        };
        let order = self.memos.iter().filter(|x| x.project == target && x.parent.is_none()).map(|x| x.order).max().unwrap_or(0) + 1;
        let groups: Vec<u64> = self.project(target).map(|p| p.groups.iter().map(|g| g.id).collect()).unwrap_or_default();
        let mut dock = self.next_dock_order(target);
        let mut map = std::collections::HashMap::new();
        for &old in &ids {
            let nid = self.new_id();
            map.insert(old, nid);
        }
        let now = Local::now();
        let mut out = Vec::new();
        for &old in &ids {
            let Some(src) = self.memo(old).cloned() else { continue };
            let mut m = src;
            let nid = map[&old];
            m.id = nid;
            m.project = target;
            if old == id {
                m.parent = None;
                m.order = order;
                m.trashed = None;
            } else {
                m.parent = m.parent.and_then(|p| map.get(&p).copied());
            }
            if m.group.map(|g| !groups.contains(&g)).unwrap_or(false) {
                m.group = None;
            }
            if m.capture_box {
                // The copy is an ordinary note: image markers go in the body instead of thumbnails
                m.capture_box = false;
                m.body = m.attachments.iter().map(|a| crate::app::ref_tag(a)).collect();
            }
            m.dock_order = if m.docked {
                dock += 1;
                Some(dock - 1)
            } else {
                None
            };
            m.created = now;
            m.updated = now;
            // Copy attachment files
            let dir = data_dir().join("attachments").join(nid.to_string());
            for a in m.attachments.iter_mut().filter(|a| !a.linked) {
                let src = std::path::Path::new(&a.path);
                if let Some(name) = src.file_name() {
                    let _ = std::fs::create_dir_all(&dir);
                    let mut dest = dir.join(name);
                    let mut k = 2;
                    while dest.exists() {
                        dest = dir.join(format!("{k}_{}", name.to_string_lossy()));
                        k += 1;
                    }
                    if std::fs::copy(src, &dest).is_ok() {
                        a.path = dest.to_string_lossy().into();
                    } else {
                        // If copying failed, keep a link (so deleting the copy does not delete the original file)
                        a.linked = true;
                    }
                }
            }
            out.push(m);
        }
        self.memos.extend(out);
        map.get(&id).copied()
    }

    /// To the trash (children are hidden with it)
    pub fn trash_memo(&mut self, id: u64) {
        let now = Local::now();
        if let Some(m) = self.memo_mut(id).filter(|m| !m.capture_box) {
            m.trashed = Some(now);
        }
    }

    pub fn restore_memo(&mut self, id: u64) {
        // If any ancestor is in the trash or gone, restore it at the end of the top level
        let alive = self.ancestors_alive(id);
        let proj = self.memo(id).map(|m| m.project);
        let end = proj.map(|p| self.next_order(p, None)).unwrap_or(1);
        let proj_ok = proj.and_then(|p| self.project(p)).map(|p| p.trashed.is_none()).unwrap_or(false);
        if let Some(m) = self.memo_mut(id) {
            m.trashed = None;
            if !alive {
                m.parent = None;
                m.order = end;
            }
        }
        if !proj_ok {
            if let Some(p) = proj.and_then(|p| self.project_mut(p)) {
                p.trashed = None;
            }
        }
    }

    /// Delete permanently (with children and attachment copies)
    /// files: also delete attachment files (copies) made by the notes; empty attachment folders are removed too
    pub fn purge_memo(&mut self, id: u64, files: bool) {
        let ids = self.subtree(id);
        let mut gone: Vec<String> = vec![];
        if files {
            for m in self.memos.iter().filter(|m| ids.contains(&m.id)) {
                for a in m.attachments.iter().filter(|a| !a.linked) {
                    let _ = remove_att_file(&a.path);
                    gone.push(a.path.clone());
                }
            }
        }
        self.memos.retain(|m| !ids.contains(&m.id));
        // Also drop references to the deleted files from other notes (capture collection etc.)
        for p in gone {
            self.drop_refs(&p);
        }
        if files {
            for i in &ids {
                remove_empty_att_dir(*i);
            }
        }
    }

    /// Remove attachments pointing to path from every note (and ![label] in the body). The file itself is not touched
    pub fn drop_refs(&mut self, path: &str) {
        for m in self.memos.iter_mut() {
            let labels: Vec<String> = m.attachments.iter().filter(|a| a.path == path).map(|a| a.label.clone()).collect();
            if labels.is_empty() {
                continue;
            }
            m.attachments.retain(|a| a.path != path);
            for l in labels {
                m.strip_image_tag(&l);
            }
        }
    }

    /// The capture collection note of board p (created if missing: starts as a bottom tag)
    pub fn capture_box(&mut self, p: u64) -> u64 {
        if let Some(id) = self.memos.iter().find(|m| m.project == p && m.capture_box).map(|m| m.id) {
            // If it is under a note in the trash, new captures would be invisible, so bring it to the top level
            let alive = self.ancestors_alive(id);
            let end = self.next_order(p, None);
            if let Some(m) = self.memo_mut(id) {
                m.trashed = None;
                if !alive {
                    m.parent = None;
                    m.order = end;
                }
            }
            return id;
        }
        let next = self.memos.iter().filter(|m| m.docked).filter_map(|m| m.dock_order).max().map(|x| x + 1).unwrap_or(1_000_000);
        let id = self.add_memo(p, None);
        if let Some(m) = self.memo_mut(id) {
            m.title = tr("캡처 모음").into();
            m.capture_box = true;
            m.mode = ViewMode::Full;
            m.docked = true;
            m.dock_order = Some(next);
        }
        id
    }

    /// Number of files deleted on permanent delete (only copies made by the notes, not links)
    pub fn owned_files(&self, id: u64) -> usize {
        let ids = self.subtree(id);
        self.memos.iter().filter(|m| ids.contains(&m.id)).map(|m| m.attachments.iter().filter(|a| !a.linked).count()).sum()
    }

    pub fn purge_project(&mut self, id: u64, files: bool) {
        let roots: Vec<u64> = self.memos.iter().filter(|m| m.project == id && m.parent.is_none()).map(|m| m.id).collect();
        for r in roots {
            self.purge_memo(r, files);
        }
        self.memos.retain(|m| m.project != id);
        self.projects.retain(|p| p.id != id);
    }

    /// Short name of a note for display (the title, or a few words of the first line)
    pub fn short_title(m: &Memo) -> String {
        let t = m.title.trim();
        if !t.is_empty() {
            return t.to_string();
        }
        let first_raw = m.body.lines().find(|l| !crate::listedit::strip_marker(l).trim().is_empty()).unwrap_or("");
        // Shown without list markers (•, -, 1.)
        let first = crate::listedit::strip_marker(first_raw);
        let words: Vec<&str> = first.split_whitespace().take(5).collect();
        let mut s = words.join(" ");
        if s.chars().count() > 30 {
            s = s.chars().take(30).collect();
        }
        if s.is_empty() {
            tr("(빈 메모)").into()
        } else if first.split_whitespace().count() > 5 || m.body.lines().count() > 1 {
            s + "…"
        } else {
            s
        }
    }
}

/// Rename attachments to short, language-independent names and update references in the body (and per-character style positions)
pub fn rename_labels_v4(m: &mut Memo) {
    let mut map: Vec<(String, String)> = vec![];
    let mut used: Vec<String> = m.attachments.iter().map(|a| a.label.clone()).collect();
    for a in m.attachments.iter_mut() {
        let conv = [("이미지", "img"), ("Image", "img"), ("파일", "file"), ("File", "file")]
            .iter()
            .find_map(|(old, new)| a.label.strip_prefix(old).and_then(|d| d.parse::<u32>().ok()).map(|n| (*new, n)));
        let Some((pre, mut n)) = conv else { continue };
        while used.contains(&format!("{pre}{n}")) {
            n += 1;
        }
        let nl = format!("{pre}{n}");
        used.push(nl.clone());
        map.push((a.label.clone(), nl.clone()));
        a.label = nl;
    }
    if map.is_empty() {
        return;
    }
    let base = m.base_style();
    let chars: Vec<char> = m.body.chars().collect();
    let st = crate::richtext::expand(&m.styles, chars.len(), base);
    let (mut oc, mut os) = (Vec::with_capacity(chars.len()), Vec::with_capacity(chars.len()));
    let mut i = 0;
    while i < chars.len() {
        let lead = if chars[i] == '@' { 1 } else if chars[i] == '!' && chars.get(i + 1) == Some(&'[') { 2 } else { 0 };
        if lead > 0 {
            let hit = map.iter().find(|(old, _)| {
                let o: Vec<char> = old.chars().collect();
                let e = i + lead + o.len();
                e <= chars.len() && chars[i + lead..e] == o[..] && !chars.get(e).map(|c| c.is_ascii_digit()).unwrap_or(false)
            });
            if let Some((old, new)) = hit {
                let s0 = st[i];
                for k in 0..lead {
                    oc.push(chars[i + k]);
                    os.push(st[i + k]);
                }
                for ch in new.chars() {
                    oc.push(ch);
                    os.push(s0);
                }
                i += lead + old.chars().count();
                continue;
            }
        }
        oc.push(chars[i]);
        os.push(st[i]);
        i += 1;
    }
    m.body = oc.into_iter().collect();
    m.styles = crate::richtext::compress(&os, base);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_users_start_in_english_and_old_files_stay_korean() {
        assert_eq!(Db::default().settings.lang, "en");
        let mut v = serde_json::to_value(Db::default()).unwrap();
        v["settings"]["lang"] = "ja".into();
        assert_eq!(parse(v.to_string().as_bytes()).unwrap().settings.lang, "ja");
        v["settings"].as_object_mut().unwrap().remove("lang");
        assert_eq!(parse(v.to_string().as_bytes()).unwrap().settings.lang, "ko");
        v.as_object_mut().unwrap().remove("settings");
        assert_eq!(parse(v.to_string().as_bytes()).unwrap().settings.lang, "ko");
    }
    #[test]
    fn labels_v4() {
        let mut db = Db { next_id: 1, version: DATA_VERSION, ..Default::default() };
        let pid = db.add_project("p");
        let id = db.add_memo(pid, None);
        let m = db.memo_mut(id).unwrap();
        m.body = "a @이미지1 ![이미지10] @파일2 @이미지1x".into();
        m.attachments = ["이미지1", "이미지10", "파일2"].iter().map(|l| Attachment { label: l.to_string(), path: "x.png".into(), orig_name: "x".into(), linked: false }).collect();
        rename_labels_v4(m);
        assert_eq!(m.body, "a @img1 ![img10] @file2 @img1x");
        assert_eq!(m.attachments[2].label, "file2");
    }
}

#[cfg(test)]
mod capture_tests {
    use super::*;

    fn att(label: &str, path: &str) -> Attachment {
        Attachment { label: label.into(), path: path.into(), orig_name: "x.png".into(), linked: false }
    }

    #[test]
    fn move_and_copy_between_boards() {
        let mut db = Db::default();
        let p1 = db.add_project("a");
        let p2 = db.add_project("b");
        let top = db.add_memo(p1, None);
        let kid = db.add_memo(p1, Some(top));
        let other = db.add_memo(p2, None);
        db.memo_mut(top).unwrap().body = "hello".into();
        // Copy (with children)
        let c = db.copy_to_project(top, p2, true).unwrap();
        assert_ne!(c, top);
        let cm = db.memo(c).unwrap();
        assert_eq!((cm.project, cm.parent, cm.body.as_str()), (p2, None, "hello"));
        assert!(cm.order > db.memo(other).unwrap().order);
        let ck: Vec<u64> = db.children(p2, Some(c));
        assert_eq!(ck.len(), 1);
        assert_ne!(ck[0], kid);
        // The original is unchanged
        assert_eq!(db.memo(kid).unwrap().parent, Some(top));
        // Move
        assert!(db.move_to_project(kid, p2));
        let k = db.memo(kid).unwrap();
        assert_eq!((k.project, k.parent), (p2, None));
        assert!(db.children(p1, Some(top)).is_empty());
        // Copy without children
        let c2 = db.copy_to_project(top, p1, false).unwrap();
        assert!(db.children(p1, Some(c2)).is_empty());
    }

    #[test]
    fn strip_file_ref_whole_word_only() {
        let mut db = Db::default();
        let p = db.add_project("p".into());
        let id = db.add_memo(p, None);
        let m = db.memo_mut(id).unwrap();
        m.body = "a @file1 b @file10 c ![img1] d @file1".into();
        m.strip_image_tag("file1");
        assert_eq!(m.body, "a b @file10 c ![img1] d ");
        m.strip_image_tag("img1");
        assert_eq!(m.body, "a b @file10 c d ");
    }

    #[test]
    fn capture_numbers() {
        let dir = std::env::temp_dir().join(format!("matdol-capno-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(next_capture_no(&dir, &[], "vid"), 1);
        std::fs::write(dir.join("vid9_20260101_000000.mp4"), b"x").unwrap();
        std::fs::write(dir.join("vid10_20260101_000001.mp4"), b"x").unwrap();
        assert_eq!(next_capture_no(&dir, &[], "vid"), 11);
        assert_eq!(next_capture_no(&dir, &[], "gif"), 1);
        assert_eq!(next_capture_no(&dir, &[att("img4", "a")], "img"), 5);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn old_captures_move_to_capture_folder() {
        let root = std::env::temp_dir().join(format!("matdol-v5-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut db = Db::default();
        let mut boxes = vec![];
        for b in ["a", "b"] {
            let p = db.add_project(b);
            let bx = db.capture_box(p);
            let d = root.join(bx.to_string());
            std::fs::create_dir_all(&d).unwrap();
            let f = d.join("img1_capture_same.png");
            std::fs::write(&f, b).unwrap();
            let gone = d.join("img2_capture_gone.png");
            let m = db.memo_mut(bx).unwrap();
            m.attachments = vec![att("img1", &f.to_string_lossy()), att("img2", &gone.to_string_lossy())];
            m.body = "![img1] \n![img2] ".into();
            boxes.push((p, bx, f.to_string_lossy().to_string()));
        }
        // First board: a note sharing the file + text written directly in the capture collection
        let (p, bx, f) = boxes[0].clone();
        let other = db.add_memo(p, None);
        db.memo_mut(other).unwrap().attachments = vec![att("img7", &f)];
        db.memo_mut(bx).unwrap().body.push_str("\n내가 적은 글");
        let before = db.memos.len();
        db.move_captures_v5(&root);
        // Same names do not overwrite each other
        for (k, (_, bx, _)) in boxes.iter().enumerate() {
            let m = db.memo(*bx).unwrap();
            let np = std::path::Path::new(&m.attachments[0].path);
            assert_eq!(np.parent().unwrap(), root.join("capture"));
            assert_eq!(std::fs::read_to_string(np).unwrap(), ["a", "b"][k]);
            assert_eq!(m.attachments.len(), 2, "missing file stays listed (shown as broken)");
            assert_eq!(m.body, "");
            assert!(!root.join(bx.to_string()).exists());
        }
        assert_eq!(db.memo(other).unwrap().attachments[0].path, db.memo(bx).unwrap().attachments[0].path);
        // Handwritten text survives as one new note
        assert_eq!(db.memos.len(), before + 1);
        assert_eq!(db.memos.last().unwrap().body, "내가 적은 글");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn clear_all_captures() {
        let root = std::env::temp_dir().join(format!("matdol-clear-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let (f, linked) = (root.join("a.png"), root.join("mine.png"));
        std::fs::write(&f, b"x").unwrap();
        std::fs::write(&linked, b"x").unwrap();
        let mut db = Db::default();
        let p = db.add_project("p");
        let bx = db.capture_box(p);
        let mut l = att("img2", &linked.to_string_lossy());
        l.linked = true;
        db.memo_mut(bx).unwrap().attachments = vec![att("img1", &f.to_string_lossy()), l, att("img3", "/nowhere/gone.png")];
        let m = db.add_memo(p, None);
        db.memo_mut(m).unwrap().attachments = vec![att("img1", &f.to_string_lossy())];
        db.memo_mut(m).unwrap().body = "x ![img1] y".into();
        assert_eq!(db.clear_capture_box(m), (0, 0), "only the capture box");
        assert_eq!(db.clear_capture_box(bx), (3, 0));
        assert!(!f.exists() && linked.exists());
        assert!(db.memo(bx).unwrap().empty_capture_box());
        assert_eq!(db.memo(m).unwrap().body, "x y");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn capture_box_shared_refs() {
        let mut db = Db::default();
        let p = db.add_project("p");
        let bx = db.capture_box(p);
        assert_eq!(db.capture_box(p), bx, "one capture box per board");
        assert!(db.memo(bx).unwrap().empty_capture_box());
        let m = db.add_memo(p, None);
        {
            let b = db.memo_mut(bx).unwrap();
            b.attachments.push(att("img1", "/nowhere/a.png"));
            b.body = "![img1] ".into();
        }
        {
            let x = db.memo_mut(m).unwrap();
            x.attachments.push(att("img3", "/nowhere/a.png"));
            x.body = "hello ![img3] world".into();
        }
        // Permanently deleting the edited note also removes the reference in the capture collection
        db.purge_memo(m, true);
        let b = db.memo(bx).unwrap();
        assert!(b.attachments.is_empty());
        assert_eq!(b.body, "");
        assert!(b.empty_capture_box());
        // The capture collection does not go to the trash
        db.trash_memo(bx);
        assert!(db.memo(bx).unwrap().trashed.is_none());
    }

    #[test]
    fn newest_readable_backup_wins() {
        let dir = std::env::temp_dir().join(format!("matdol-bak-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(latest_backup(&dir).is_none());
        for (day, n) in [("20260101", 7), ("20260102", 8)] {
            let db = Db { next_id: n, ..Default::default() };
            std::fs::write(dir.join(format!("data-{day}.json")), serde_json::to_vec(&db).unwrap()).unwrap();
        }
        std::fs::write(dir.join("data-20260103.json"), b"{ \"next_id\": 9,").unwrap();
        std::fs::write(dir.join("data-20260104.json"), b"").unwrap();
        let (db, name) = latest_backup(&dir).unwrap();
        assert_eq!((db.next_id, name.as_str()), (8, "data-20260102.json"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn blank_notes() {
        let mut db = Db::default();
        let p = db.add_project("p");
        let id = db.add_memo(p, None);
        let m = db.memo_mut(id).unwrap();
        for (title, body, blank) in [("", "", true), (" ", "\n  \n", true), ("", "•", true), ("", "• \n1. ", true), ("t", "", false), ("", "• a", false)] {
            m.title = title.into();
            m.body = body.into();
            assert_eq!(m.is_blank(), blank, "{title:?} {body:?}");
        }
    }

    #[test]
    fn trashed_branches() {
        let mut db = Db::default();
        let p = db.add_project("a");
        let q = db.add_project("b");
        let top = db.add_memo(p, None);
        let mid = db.add_memo(p, Some(top));
        let low = db.add_memo(p, Some(mid));
        // Children of notes in the trash are not copied
        db.trash_memo(mid);
        let c = db.copy_to_project(top, q, true).unwrap();
        assert_eq!(db.display_order(q), vec![c]);
        // If an ancestor is in the trash, the restored note appears at the top level
        db.trash_memo(low);
        db.memo_mut(mid).unwrap().trashed = None;
        db.trash_memo(top);
        db.restore_memo(low);
        assert_eq!(db.display_order(p), vec![low]);
        // A capture collection under a trashed note reappears on the next capture
        let bx = db.capture_box(q);
        assert!(!db.shown_order(q).contains(&bx));
        db.memo_mut(bx).unwrap().parent = Some(c);
        db.trash_memo(c);
        assert_eq!(db.capture_box(q), bx);
        assert_eq!(db.memo(bx).unwrap().parent, None);
    }
}
