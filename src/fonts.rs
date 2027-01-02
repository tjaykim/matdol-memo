//! Per-note fonts. Uses fonts installed on the system (not embedded in the executable), loaded on first use.
//! All font families are registered at startup (egui panics on unknown names);
//! the actual font file is inserted at the front when a note using it is first shown.
use eframe::egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
use eframe::egui::{self, FontFamily};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// (shown name, monospace). Indices are saved, so only append
pub const FONT_CHOICES: [(&str, bool); 6] = [
    ("고정폭 (한글)", true),
    ("고정폭 (영문)", true),
    ("고딕", false),
    ("명조", false),
    ("영문 산세리프", false),
    ("영문 세리프", false),
];

pub fn family(n: u8, bold: bool) -> FontFamily {
    let n = (n as usize).min(FONT_CHOICES.len() - 1);
    FontFamily::Name(if bold { format!("f{n}b") } else { format!("f{n}") }.into())
}

/// A file shared by several fonts (.ttc) is read only once
fn file_bytes(path: &std::path::Path) -> Option<Arc<Vec<u8>>> {
    static CACHE: Mutex<Option<HashMap<std::path::PathBuf, Arc<Vec<u8>>>>> = Mutex::new(None);
    let mut g = CACHE.lock().ok()?;
    let map = g.get_or_insert_with(HashMap::new);
    if let Some(b) = map.get(path) {
        return Some(b.clone());
    }
    let b = Arc::new(std::fs::read(path).ok()?);
    map.insert(path.to_path_buf(), b.clone());
    Some(b)
}

pub fn font_data(path: &std::path::Path, index: u32) -> Option<egui::FontData> {
    let b = file_bytes(path)?;
    Some(egui::FontData::from_blob(b, index))
}

type Found = Option<(std::path::PathBuf, u32, Option<f32>)>;

/// (regular, bold) of font n: file, index inside the .ttc, weight (wght) for variable fonts
#[cfg(windows)]
fn locate(n: u8) -> (Found, Found) {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let mut dirs = vec![std::path::Path::new(&windir).join("Fonts")];
    if let Ok(la) = std::env::var("LOCALAPPDATA") {
        // Fonts installed by the user
        dirs.push(std::path::Path::new(&la).join("Microsoft").join("Windows").join("Fonts"));
    }
    let f = |name: &str, i: u32| -> Found {
        dirs.iter().map(|d| d.join(name)).find(|p| p.exists()).map(|p| (p, i, None))
    };
    // Fonts whose file names vary by version (D2Coding etc.): search by prefix
    let by_prefix = |pre: &str, bold: bool| -> Found {
        for d in &dirs {
            let Ok(rd) = std::fs::read_dir(d) else { continue };
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_lowercase();
                if name.starts_with(pre) && (name.ends_with(".ttf") || name.ends_with(".ttc")) && name.contains("bold") == bold && !name.contains("ligature") {
                    return Some((e.path(), 0, None));
                }
            }
        }
        None
    };
    match n {
        // Monospace (Korean): D2Coding if installed, otherwise Cascadia Mono (Windows 11) or Consolas + Malgun Gothic for Hangul
        0 => {
            if let Some(r) = by_prefix("d2coding", false) {
                return (Some(r), by_prefix("d2coding", true));
            }
            if let Some((p, i, _)) = f("CascadiaMono.ttf", 0) {
                return (Some((p.clone(), i, None)), Some((p, i, Some(700.0))));
            }
            (f("consola.ttf", 0), f("consolab.ttf", 0))
        }
        1 => (f("consola.ttf", 0), f("consolab.ttf", 0)),
        3 => (f("batang.ttc", 0), None),
        4 => (f("segoeui.ttf", 0), f("segoeuib.ttf", 0)),
        5 => (f("georgia.ttf", 0), f("georgiab.ttf", 0)),
        _ => (None, None),
    }
}

#[cfg(not(windows))]
fn locate(n: u8) -> (Found, Found) {
    let names: &[&str] = match n {
        0 => &["D2Coding", "Noto Sans Mono CJK KR", "NanumGothicCoding"],
        1 => &["DejaVu Sans Mono", "Liberation Mono", "Noto Sans Mono"],
        3 => &["Noto Serif CJK KR", "NanumMyeongjo", "UnBatang"],
        4 => &["DejaVu Sans", "Liberation Sans", "Noto Sans"],
        5 => &["DejaVu Serif", "Liberation Serif", "Noto Serif"],
        _ => &[],
    };
    let find = |name: &str, bold: bool| -> Found {
        let pat = if bold { format!("{name}:bold") } else { format!("{name}:regular") };
        let out = std::process::Command::new("fc-match").args(["-f", "%{file}\t%{index}\t%{family}\t%{weight}", &pat]).output().ok()?;
        let s = String::from_utf8_lossy(&out.stdout).to_string();
        let mut it = s.split('\t');
        let (file, idx, fam, weight) = (it.next()?, it.next()?, it.next()?, it.next()?);
        // fc-match returns an unrelated font when there is none, so check the name
        if !fam.split(',').any(|f| f.trim().eq_ignore_ascii_case(name)) {
            return None;
        }
        // Without a bold face the regular one is returned, so check the weight (200 = bold)
        if bold && weight.trim().parse::<f32>().unwrap_or(0.0) < 180.0 {
            return None;
        }
        Some((file.into(), idx.trim().parse().unwrap_or(0), None))
    };
    for name in names {
        if let Some(r) = find(name, false) {
            return (Some(r), find(name, true));
        }
    }
    (None, None)
}

fn load(found: &Found) -> Option<egui::FontData> {
    let (p, i, w) = found.as_ref()?;
    let fd = font_data(p, *i)?;
    Some(match w {
        Some(w) => {
            let mut t = egui::epaint::text::FontTweak::default();
            t.coords.push(b"wght", *w);
            fd.tweak(t)
        }
        None => fd,
    })
}

/// At startup: register all font names (they first show the default Korean font)
pub fn register_families(fonts: &mut egui::FontDefinitions) {
    let rest: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|n| n != "Ubuntu-Light" && n != "korean")
        .collect();
    let has_k = fonts.font_data.contains_key("korean");
    let has_kb = fonts.font_data.contains_key("korean_bold");
    for n in 0..FONT_CHOICES.len() {
        let mut reg: Vec<String> = vec![];
        if has_k {
            reg.push("korean".into());
        }
        reg.extend(rest.iter().cloned());
        if !has_k {
            reg.insert(0, "Ubuntu-Light".into());
        }
        let mut bold: Vec<String> = vec![];
        if has_kb {
            bold.push("korean_bold".into());
        }
        bold.extend(reg.iter().cloned());
        fonts.families.insert(family(n as u8, false), reg);
        fonts.families.insert(family(n as u8, true), bold);
    }
}

/// Call before using font n: the first time, read the file and put it at the front of that family
pub fn ensure(ctx: &egui::Context, n: u8) {
    static DONE: Mutex<u64> = Mutex::new(0);
    let n = n.min(FONT_CHOICES.len() as u8 - 1);
    {
        let Ok(mut d) = DONE.lock() else { return };
        if *d & (1 << n) != 0 {
            return;
        }
        *d |= 1 << n;
    }
    if n == 2 {
        return; // Gothic = the default Korean font as is
    }
    let (reg, bold) = locate(n);
    let mut fams_reg = vec![InsertFontFamily { family: family(n, false), priority: FontPriority::Highest }];
    if reg.is_some() {
        if bold.is_none() {
            // Fonts without a bold face (Batang etc.): bold uses the default bold font, with this font only for its missing glyphs
            fams_reg.push(InsertFontFamily { family: family(n, true), priority: FontPriority::Lowest });
        }
        if let Some(fd) = load(&reg) {
            ctx.add_font(FontInsert { name: format!("font{n}"), data: fd, families: fams_reg });
        }
    }
    if bold.is_some() {
        if let Some(fd) = load(&bold) {
            ctx.add_font(FontInsert {
                name: format!("font{n}b"),
                data: fd,
                families: vec![InsertFontFamily { family: family(n, true), priority: FontPriority::Highest }],
            });
        }
    }
    ctx.request_repaint();
}

/// Font groups already added per context (tests use several contexts)
fn done_list(ctx: &egui::Context, what: &'static str, add: Option<&str>) -> Vec<String> {
    ctx.data_mut(|d| {
        let v = d.get_temp_mut_or_default::<Vec<String>>(egui::Id::new(what));
        if let Some(a) = add {
            v.push(a.to_string());
        }
        v.clone()
    })
}

/// Where the fonts of a language go: (regular font, bold font)
fn lang_places(ui_first: bool, bold_first: bool, has_bold: bool) -> (Vec<InsertFontFamily>, Vec<InsertFontFamily>) {
    let place = |family: FontFamily, first: bool| InsertFontFamily { family, priority: if first { FontPriority::Highest } else { FontPriority::Lowest } };
    let bold_name = FontFamily::Name("bold".into());
    let no_bold = bold_first && !has_bold;
    let mut reg = vec![place(FontFamily::Proportional, ui_first), place(FontFamily::Monospace, false), place(bold_name.clone(), no_bold)];
    let mut bold = vec![place(bold_name, true)];
    for n in 0..FONT_CHOICES.len() as u8 {
        reg.push(place(family(n, false), bold_first && n == 2));
        reg.push(place(family(n, true), no_bold && n == 2));
        bold.push(place(family(n, true), n == 2));
    }
    (reg, bold)
}

/// Put an already loaded font in its places
fn put(defs: &mut egui::FontDefinitions, name: &str, places: Vec<InsertFontFamily>) {
    for p in places {
        let list = defs.families.entry(p.family).or_default();
        list.retain(|n| n != name);
        match p.priority {
            FontPriority::Highest => list.insert(0, name.to_string()),
            FontPriority::Lowest => list.push(name.to_string()),
        }
    }
}

/// Find and add fonts for the chosen UI language. Korean fonts lack its script (Thai, Hindi, Arabic, kana, simplified/traditional Han)
/// or draw it differently (full-width Cyrillic, accented Vietnamese letters from another font). Otherwise added at the end as a fallback.
/// Fonts of the language used before become fallbacks, so that they no longer decide the look of the new one
pub fn ensure_lang(ctx: &egui::Context, lang: &str) {
    // (font group, also first for UI text, also first for bold/gothic)
    let want = match lang {
        "ja" => Some(("ja", true, false)),
        "zh" => Some(("zh", true, false)),
        "zh-TW" => Some(("zh-TW", true, true)),
        "vi" => Some(("latin", true, true)),
        "th" => Some(("th", true, true)),
        "hi" => Some(("hi", true, true)),
        "ar" => Some(("ar", true, true)),
        // The built-in font is enough for regular text; only the bold Korean font lacks or widens the letters
        "ru" | "tr" => Some(("latin", false, true)),
        _ => None,
    };
    let key = want.map(|(group, ui_first, _)| format!("{group}{ui_first}")).unwrap_or_default();
    let now = egui::Id::new("fonts_lang_now");
    let before = ctx.data_mut(|d| std::mem::replace(d.get_temp_mut_or_default::<String>(now), key.clone()));
    if before == key {
        return;
    }
    let loaded = done_list(ctx, "fonts_lang", None);
    if !loaded.is_empty() {
        let mut defs = ctx.fonts(|f| f.definitions().clone());
        for list in defs.families.values_mut() {
            // Stable sort: the others keep their order
            list.sort_by_key(|n| n.starts_with("lang_"));
        }
        if let Some((_, ui_first, bold_first)) = want.filter(|_| loaded.contains(&key)) {
            let (name, name_b) = (format!("lang_{key}"), format!("lang_{key}_b"));
            let has_bold = defs.font_data.contains_key(&name_b);
            let (reg, bold) = lang_places(ui_first, bold_first, has_bold);
            if defs.font_data.contains_key(&name) {
                put(&mut defs, &name, reg);
            }
            if has_bold {
                put(&mut defs, &name_b, bold);
            }
        }
        ctx.set_fonts(defs);
        ctx.request_repaint();
    }
    let Some((group, ui_first, bold_first)) = want else { return };
    if loaded.contains(&key) {
        return;
    }
    done_list(ctx, "fonts_lang", Some(&key));
    let bold = if bold_first { locate_group(group, true, None).and_then(|(p, i)| font_data(&p, i)) } else { None };
    let (reg_places, bold_places) = lang_places(ui_first, bold_first, bold.is_some());
    if let Some(fd) = locate_group(group, false, None).and_then(|(p, i)| font_data(&p, i)) {
        ctx.add_font(FontInsert { name: format!("lang_{key}"), data: fd, families: reg_places });
    }
    if let Some(fd) = bold {
        ctx.add_font(FontInsert { name: format!("lang_{key}_b"), data: fd, families: bold_places });
    }
    ctx.request_repaint();
}

fn is_kana(c: char) -> bool {
    matches!(c as u32, 0x3041..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F)
}

fn is_han(c: char) -> bool {
    matches!(c as u32, 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x3100..=0x312F)
}

/// Character → font group containing it. None = assumed to be in the default fonts
fn group_of(c: char) -> Option<&'static str> {
    Some(match c as u32 {
        0..=0xBF => return None,
        _ if is_kana(c) => "ja",
        _ if is_han(c) => "zh",
        0xC0..=0x52F | 0x1C80..=0x1CFF | 0x1E00..=0x1FFF => "latin",
        0x530..=0x58F => "hy",
        0x10A0..=0x10FF => "ka",
        0x590..=0x5FF | 0xFB1D..=0xFB4F => "he",
        0x600..=0x8FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFC => "ar",
        0x900..=0x97F => "hi",
        0x980..=0x9FF => "bn",
        0xA00..=0xA7F => "pa",
        0xA80..=0xAFF => "gu",
        0xB00..=0xB7F => "or",
        0xB80..=0xBFF => "ta",
        0xC00..=0xC7F => "te",
        0xC80..=0xCFF => "kn",
        0xD00..=0xD7F => "ml",
        0xD80..=0xDFF => "si",
        0xE00..=0xE7F => "th",
        0xE80..=0xEFF => "lo",
        0x1000..=0x109F => "my",
        0x1200..=0x139F => "am",
        0x1780..=0x17FF => "km",
        _ => return None,
    })
}

/// If the text has characters missing from the Korean font, find fonts for them and add them as fallbacks (so they do not show as □).
/// Read only when needed. true = the new font takes effect next frame, so call again then
pub fn ensure_text<'a>(ctx: &egui::Context, texts: impl Iterator<Item = &'a str>) -> bool {
    let chars: std::collections::BTreeSet<char> = texts.flat_map(|t| t.chars()).filter(|c| group_of(*c).is_some()).collect();
    if chars.is_empty() {
        return false;
    }
    // A font just added takes effect next frame: judging earlier would load unnecessary fonts
    let at_id = egui::Id::new("fonts_added_at");
    if ctx.data(|d| d.get_temp::<std::time::Instant>(at_id)).map(|t| t.elapsed().as_millis() < 200).unwrap_or(false) {
        ctx.request_repaint_after(std::time::Duration::from_millis(220));
        return true;
    }
    let id = egui::FontId::proportional(14.0);
    let missing: Vec<char> = ctx.fonts_mut(|f| chars.into_iter().filter(|c| !f.has_glyph(&id, *c)).collect());
    if missing.is_empty() {
        return false;
    }
    let mut order: Vec<&'static str> = vec![];
    let han: &[&'static str] = if missing.iter().any(|c| is_kana(*c)) {
        &["ja", "zh", "zh-TW"]
    } else if crate::i18n::lang() == crate::i18n::Lang::ZhTw {
        &["zh-TW", "zh", "ja"]
    } else {
        &["zh", "ja", "zh-TW"]
    };
    for c in &missing {
        match group_of(*c) {
            Some("ja" | "zh") => order.extend(han),
            Some(g) => order.push(g),
            None => {}
        }
    }
    let added = done_list(ctx, "fonts_more", None);
    let Some(group) = order.into_iter().find(|g| !added.iter().any(|a| a == g)) else { return false };
    done_list(ctx, "fonts_more", Some(group));
    let one = missing.iter().copied().find(|c| group_of(*c) == Some(group));
    if let Some(fd) = locate_group(group, false, one).and_then(|(p, i)| font_data(&p, i)) {
        let mut names = vec![FontFamily::Proportional, FontFamily::Monospace, FontFamily::Name("bold".into())];
        names.extend((0..FONT_CHOICES.len() as u8).flat_map(|n| [family(n, false), family(n, true)]));
        let families = names.into_iter().map(|family| InsertFontFamily { family, priority: FontPriority::Lowest }).collect();
        ctx.add_font(FontInsert { name: format!("more_{group}"), data: fd, families });
        ctx.data_mut(|d| d.insert_temp(at_id, std::time::Instant::now()));
    }
    // Even if that font was missing, another group may contain the characters, so try once more
    ctx.request_repaint();
    true
}

/// File and .ttc index of a font group. _one = a character it must contain (when the name is not found, Linux only)
#[cfg(windows)]
fn locate_group(group: &str, bold: bool, _one: Option<char>) -> Option<(std::path::PathBuf, u32)> {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let dir = std::path::Path::new(&windir).join("Fonts");
    let names: &[&str] = match (group, bold) {
        ("ja", _) => &["YuGothM.ttc", "meiryo.ttc", "msgothic.ttc"],
        ("zh", _) => &["msyh.ttc", "Deng.ttf", "simsun.ttc"],
        ("zh-TW", true) => &["msjhbd.ttc"],
        ("zh-TW", false) => &["msjh.ttc", "mingliu.ttc", "msyh.ttc"],
        ("th" | "lo" | "km", false) => &["LeelawUI.ttf", "leelawui.ttf", "tahoma.ttf"],
        ("th" | "lo" | "km", true) => &["LeelaUIb.ttf", "leelauib.ttf", "tahomabd.ttf"],
        ("hi" | "bn" | "pa" | "gu" | "or" | "ta" | "te" | "kn" | "ml" | "si", false) => &["Nirmala.ttc", "Nirmala.ttf", "mangal.ttf"],
        ("hi" | "bn" | "pa" | "gu" | "or" | "ta" | "te" | "kn" | "ml" | "si", true) => &["NirmalaB.ttf", "mangalb.ttf"],
        ("my", false) => &["mmrtext.ttf"],
        ("am", false) => &["ebrima.ttf", "nyala.ttf"],
        (_, false) => &["segoeui.ttf", "tahoma.ttf", "arial.ttf"],
        ("latin" | "ar" | "he" | "ka", true) => &["segoeuib.ttf", "tahomabd.ttf", "arialbd.ttf"],
        _ => &[],
    };
    names.iter().map(|n| dir.join(n)).find(|p| p.exists()).map(|p| (p, 0))
}

#[cfg(not(windows))]
fn locate_group(group: &str, bold: bool, one: Option<char>) -> Option<(std::path::PathBuf, u32)> {
    let names: &[&str] = match group {
        "ja" => &["Noto Sans CJK JP", "Noto Sans JP", "IPAGothic", "IPAexGothic", "TakaoGothic", "VL Gothic"],
        "zh" => &["Noto Sans CJK SC", "Noto Sans SC", "WenQuanYi Micro Hei", "WenQuanYi Zen Hei", "Droid Sans Fallback"],
        "zh-TW" => &["Noto Sans CJK TC", "Noto Sans TC", "AR PL UMing TW", "WenQuanYi Micro Hei", "Droid Sans Fallback"],
        "th" => &["Noto Sans Thai", "Noto Sans Thai Looped", "Loma", "Garuda", "Waree"],
        "hi" => &["Noto Sans Devanagari", "Lohit Devanagari", "Gargi", "FreeSans"],
        "ar" => &["Noto Sans Arabic", "Noto Naskh Arabic", "KacstOne", "DejaVu Sans", "FreeSans"],
        "he" => &["Noto Sans Hebrew", "DejaVu Sans"],
        "latin" => &["Noto Sans", "DejaVu Sans", "Liberation Sans", "FreeSans"],
        "ka" => &["Noto Sans Georgian", "DejaVu Sans"],
        "hy" => &["Noto Sans Armenian", "DejaVu Sans"],
        "bn" => &["Noto Sans Bengali", "Lohit Bengali"],
        "pa" => &["Noto Sans Gurmukhi", "Lohit Gurmukhi"],
        "gu" => &["Noto Sans Gujarati", "Lohit Gujarati"],
        "or" => &["Noto Sans Oriya", "Lohit Odia"],
        "ta" => &["Noto Sans Tamil", "Lohit Tamil"],
        "te" => &["Noto Sans Telugu", "Lohit Telugu"],
        "kn" => &["Noto Sans Kannada", "Lohit Kannada"],
        "ml" => &["Noto Sans Malayalam", "Lohit Malayalam"],
        "si" => &["Noto Sans Sinhala"],
        "lo" => &["Noto Sans Lao", "Phetsarath OT"],
        "my" => &["Noto Sans Myanmar", "Padauk"],
        "am" => &["Noto Sans Ethiopic", "Abyssinica SIL"],
        "km" => &["Noto Sans Khmer", "Khmer OS"],
        _ => &["Noto Sans", "DejaVu Sans"],
    };
    let ask = |pat: &str| -> Option<(std::path::PathBuf, u32, String, f32)> {
        let out = std::process::Command::new("fc-match").args(["-f", "%{file}\t%{index}\t%{family}\t%{weight}", pat]).output().ok()?;
        let s = String::from_utf8_lossy(&out.stdout).to_string();
        let mut it = s.split('\t');
        Some((it.next()?.into(), it.next()?.trim().parse().unwrap_or(0), it.next()?.to_string(), it.next()?.trim().parse().unwrap_or(0.0)))
    };
    let style = if bold { "bold" } else { "regular" };
    for name in names {
        let Some((file, idx, fam, weight)) = ask(&format!("{name}:{style}")) else { continue };
        // Missing fonts return something unrelated, so check the name. Without a bold face the regular one is returned (200 = bold)
        if fam.split(',').any(|f| f.trim().eq_ignore_ascii_case(name)) && (!bold || weight >= 180.0) {
            return Some((file, idx));
        }
    }
    // macOS has no fc-match by default; this font covers most scripts
    let mac = std::path::PathBuf::from("/System/Library/Fonts/Supplemental/Arial Unicode.ttf");
    if cfg!(target_os = "macos") && mac.exists() {
        return Some((mac, 0));
    }
    // Not found by name: any font containing the character
    let c = one.filter(|_| !bold)?;
    ask(&format!(":charset={:x}:{style}", c as u32)).map(|(f, i, ..)| (f, i))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The built-in font with other vertical metrics (in 1/1000 of the font size)
    fn with_metrics(ascent: i32, descent: i32, gap: i32) -> egui::FontDefinitions {
        let mut defs = egui::FontDefinitions::default();
        let mut b = defs.font_data["Ubuntu-Light"].font.as_ref().as_ref().to_vec();
        let table = |b: &[u8], tag: &[u8]| {
            let n = u16::from_be_bytes([b[4], b[5]]) as usize;
            let r = (0..n).map(|i| 12 + i * 16).find(|r| &b[*r..r + 4] == tag).unwrap();
            u32::from_be_bytes(b[r + 8..r + 12].try_into().unwrap()) as usize
        };
        let head = table(&b, b"head");
        let upm = u16::from_be_bytes([b[head + 18], b[head + 19]]) as i32;
        let (hhea, os2) = (table(&b, b"hhea"), table(&b, b"OS/2"));
        for (i, v) in [ascent, descent, gap].into_iter().enumerate() {
            let v = ((v * upm / 1000) as i16).to_be_bytes();
            b[hhea + 4 + i * 2..][..2].copy_from_slice(&v);
            b[os2 + 68 + i * 2..][..2].copy_from_slice(&v);
        }
        defs.font_data.insert("Ubuntu-Light".into(), Arc::new(egui::FontData::from_owned(b)));
        defs
    }

    /// (height of a row, middle of the letter H) at font size 20
    fn row(defs: egui::FontDefinitions) -> (f32, f32) {
        let ctx = egui::Context::default();
        ctx.set_fonts(defs);
        let mut r = (0.0, 0.0);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let g = ui.painter().layout_no_wrap("H".into(), egui::FontId::proportional(20.0), egui::Color32::BLACK);
            r = (g.size().y, g.mesh_bounds.center().y);
        });
        out.textures_delta.clear();
        r
    }

    /// Yu Gothic has a large line gap: text must still be in the middle of its row, not at the top
    #[test]
    fn line_gap_keeps_text_centered() {
        let (h0, mid0) = row(with_metrics(880, -120, 0));
        let (h1, mid1) = row(with_metrics(880, -120, 500));
        assert!((h0 - 20.0).abs() < 0.5, "{h0}");
        assert!((h1 - 24.0).abs() < 0.5, "{h1}");
        assert!(((mid1 - h1 / 2.0) - (mid0 - h0 / 2.0)).abs() <= 1.0, "{mid0}/{h0} {mid1}/{h1}");
    }

    /// Switching to another language and back gives the same font order for what is on screen
    #[test]
    fn language_fonts_step_back() {
        let ctx = egui::Context::default();
        crate::setup_fonts(&ctx);
        let first = |lang: &str| -> Vec<Option<String>> {
            ensure_lang(&ctx, lang);
            ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
            [FontFamily::Proportional, FontFamily::Name("bold".into()), family(2, false), family(2, true)]
                .iter()
                .map(|f| ctx.fonts(|x| x.definitions().families[f].first().cloned()))
                .collect()
        };
        let langs = ["ko", "ja", "th", "en", "ja", "ru", "vi", "ko", "th"];
        let fresh: Vec<_> = langs.iter().map(|l| (*l, first(l))).collect();
        for (i, (l, f)) in fresh.iter().enumerate() {
            let same = fresh.iter().find(|(k, _)| k == l).unwrap();
            assert_eq!(&same.1, f, "{l} #{i}");
        }
        assert_eq!(fresh[0].1, fresh[3].1); // Korean and English use the default fonts
    }
}
