//! Current keyboard input language → symbol shown in the bubble below the cursor.
//! English (Latin) is "A"; other languages use a letter of theirs (ㄱ, あ, 中, Я, ع ...) or a two-letter code (DE, FR ...).
//! Symbols with letter case are stored in uppercase and shown according to CapsLock (label).

/// Text for the bubble: uppercase with CapsLock, otherwise lowercase. Scripts without case are unchanged
pub fn label(sym: &str, caps: bool) -> String {
    if caps || !cased(sym) { sym.to_string() } else { sym.to_lowercase() }
}

/// Whether the symbol depends on CapsLock (full-width Ａ is a state of the Japanese IME and stays as is)
pub fn cased(sym: &str) -> bool {
    sym != "Ａ" && sym.to_lowercase() != sym
}

/// Windows language id (LANGID) → symbol. open = IME on, mode = conversion state
/// (IME_CMODE_NATIVE 1, KATAKANA 2, FULLSHAPE 8)
#[cfg(any(windows, test))]
pub fn lang_sym(langid: u16, open: bool, mode: u32) -> &'static str {
    let native = open && mode & 1 != 0;
    // Same primary language id but a different script (Cyrillic for Serbian/Bosnian and Azerbaijani/Uzbek)
    match langid {
        0x0c1a | 0x1c1a | 0x281a | 0x301a | 0x201a => return "Ђ",
        0x081a | 0x181a | 0x241a | 0x2c1a => return "SR",
        0x141a => return "BS",
        0x082c | 0x0843 => return "Я",
        0x0846 => return "ع",
        _ => {}
    }
    match langid & 0x3ff {
        0x12 => if mode & 1 != 0 { "ㄱ" } else { "A" },
        0x04 => if native { "中" } else { "A" },
        0x11 => match (open, mode & 1 != 0, mode & 2 != 0, mode & 8 != 0) {
            (true, true, true, _) => "ア",
            (true, true, false, _) => "あ",
            (true, false, _, true) => "Ａ",
            _ => "A",
        },
        0x09 => "A",
        // Cyrillic
        0x19 => "Я",
        0x22 => "Ї",
        0x23 => "Ў",
        0x02 => "Ъ",
        0x2f => "Ѓ",
        0x3f => "Қ",
        0x40 => "Ң",
        0x44 => "Ә",
        0x28 => "Ҷ",
        0x50 => "Ө",
        // Greek, Armenian, Georgian, Ethiopic
        0x08 => "Ω",
        0x2b => "Ա",
        0x37 => "ა",
        0x5e | 0x73 => "አ",
        // Right-to-left scripts
        0x01 | 0x59 | 0x63 | 0x80 | 0x92 => "ع",
        0x29 => "گ",
        0x20 => "ٹ",
        0x0d => "א",
        // Southeast Asia
        0x1e => "ก",
        0x54 => "ກ",
        0x53 => "ក",
        0x55 => "က",
        // India and neighbors
        0x39 | 0x4f => "अ",
        0x4e => "म",
        0x61 => "न",
        0x57 => "क",
        0x45 | 0x4d => "অ",
        0x46 => "ਅ",
        0x47 => "અ",
        0x48 => "ଅ",
        0x49 => "அ",
        0x4a => "అ",
        0x4b => "ಅ",
        0x4c => "അ",
        0x5b => "අ",
        // Languages using the Latin alphabet: two-letter codes (only Vietnamese has its own letter)
        0x2a => "Ư",
        0x07 => "DE",
        0x0c => "FR",
        0x0a => "ES",
        0x10 => "IT",
        0x16 => "PT",
        0x21 => "ID",
        0x1f => "TR",
        0x13 => "NL",
        0x15 => "PL",
        0x1d => "SV",
        0x14 => "NO",
        0x06 => "DA",
        0x0b => "FI",
        0x05 => "CS",
        0x0e => "HU",
        0x18 => "RO",
        0x1b => "SK",
        0x24 => "SL",
        0x1a => "HR",
        0x25 => "ET",
        0x26 => "LV",
        0x27 => "LT",
        0x0f => "IS",
        0x03 => "CA",
        0x2d => "EU",
        0x56 => "GL",
        0x3e => "MS",
        0x64 => "TL",
        0x41 => "SW",
        0x36 => "AF",
        0x1c => "SQ",
        0x3a => "MT",
        0x3c => "GA",
        0x52 => "CY",
        0x2c => "AZ",
        0x43 => "UZ",
        0x6e => "LB",
        0x35 => "ZU",
        0x68 => "HA",
        0x6a => "YO",
        0x70 => "IG",
        _ => if native { "文" } else { "A" },
    }
}

/// Linux keyboard layout name (XKB) → symbol. None = English, or a layout whose script is switched by an IME, so the name alone does not tell
#[cfg(any(not(windows), test))]
pub fn xkb_sym(layout: &str, variant: &str) -> Option<&'static str> {
    // Romanized variants (e.g. variants of us rather than the Russian layout) are covered by the layout name
    Some(match layout {
        "ru" => "Я",
        "ua" => "Ї",
        "by" => "Ў",
        "bg" => "Ъ",
        "mk" => "Ѓ",
        "kz" => "Қ",
        "kg" => "Ң",
        "tj" => "Ҷ",
        "mn" => "Ө",
        "rs" | "me" => if variant.starts_with("latin") || (layout == "me" && !variant.starts_with("cyrillic")) { "SR" } else { "Ђ" },
        "ba" => "BS",
        "gr" => "Ω",
        "am" => "Ա",
        "ge" => if variant == "ru" { "Я" } else { "ა" },
        "et" => "አ",
        "ara" | "iq" | "sy" | "ma" | "dz" | "eg" | "af" => "ع",
        "ir" => "گ",
        "pk" => "ٹ",
        "il" => "א",
        "th" => "ก",
        "la" => "ກ",
        "kh" => "ក",
        "mm" => "က",
        "np" => "न",
        "bd" => "অ",
        "lk" => if variant.starts_with("tam") { "அ" } else { "අ" },
        "in" => match variant.get(..3).unwrap_or("") {
            "ben" => "অ",
            "guj" => "અ",
            "gur" | "jhe" => "ਅ",
            "kan" => "ಅ",
            "mal" => "അ",
            "ori" => "ଅ",
            "tam" => "அ",
            "tel" => "అ",
            "urd" => "ٹ",
            "mar" => "म",
            "eng" => return None,
            _ => "अ",
        },
        "vn" => "Ư",
        "de" | "at" => "DE",
        "ch" => if variant.starts_with("fr") { "FR" } else { "DE" },
        "fr" => "FR",
        "be" => "FR",
        "ca" => if variant == "eng" { return None } else { "FR" },
        "es" => if variant == "cat" { "CA" } else { "ES" },
        "latam" => "ES",
        "it" => "IT",
        "pt" | "br" => "PT",
        "id" => "ID",
        "tr" => "TR",
        "nl" => "NL",
        "pl" => "PL",
        "se" => "SV",
        "no" => "NO",
        "dk" => "DA",
        "fi" => "FI",
        "cz" => "CS",
        "hu" => "HU",
        "ro" => "RO",
        "sk" => "SK",
        "si" => "SL",
        "hr" => "HR",
        "ee" => "ET",
        "lv" => "LV",
        "lt" => "LT",
        "is" => "IS",
        "my" => "MS",
        "ph" => "TL",
        "ke" | "tz" => "SW",
        "al" => "SQ",
        "mt" => "MT",
        "az" => "AZ",
        "uz" => "UZ",
        _ => return None,
    })
}

/// Script of a character → symbol (digits and symbols are not judged)
pub fn script_sym(c: char) -> Option<&'static str> {
    match c as u32 {
        0xAC00..=0xD7A3 | 0x3130..=0x318F | 0x1100..=0x11FF => Some("ㄱ"),
        0x3040..=0x309F => Some("あ"),
        0x30A0..=0x30FF => Some("ア"),
        // Han characters, Bopomofo (Traditional Chinese input)
        0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0x3100..=0x312F | 0x31A0..=0x31BF => Some("中"),
        0x0406 | 0x0407 | 0x0456 | 0x0457 | 0x0404 | 0x0454 | 0x0490 | 0x0491 => Some("Ї"),
        0x0400..=0x04FF => Some("Я"),
        0x0370..=0x03FF => Some("Ω"),
        0x0531..=0x058F => Some("Ա"),
        0x10A0..=0x10FF => Some("ა"),
        0x0600..=0x06FF | 0x0750..=0x077F => Some("ع"),
        0x0590..=0x05FF => Some("א"),
        0x0E00..=0x0E7F => Some("ก"),
        0x0E80..=0x0EFF => Some("ກ"),
        0x1780..=0x17FF => Some("ក"),
        0x1000..=0x109F => Some("က"),
        0x0900..=0x097F => Some("अ"),
        0x0980..=0x09FF => Some("অ"),
        0x0A00..=0x0A7F => Some("ਅ"),
        0x0A80..=0x0AFF => Some("અ"),
        0x0B00..=0x0B7F => Some("ଅ"),
        0x0B80..=0x0BFF => Some("அ"),
        0x0C00..=0x0C7F => Some("అ"),
        0x0C80..=0x0CFF => Some("ಅ"),
        0x0D00..=0x0D7F => Some("അ"),
        0x0D80..=0x0DFF => Some("අ"),
        0x1200..=0x137F => Some("አ"),
        // Letters used only in Vietnamese
        0x1EA0..=0x1EF9 | 0x01A0 | 0x01A1 | 0x01AF | 0x01B0 | 0x0110 | 0x0111 => Some("Ư"),
        // Other Latin letters (é, ü, ş ...)
        0x00C0..=0x024F if c.is_alphabetic() => Some("A"),
        _ if c.is_ascii_alphabetic() => Some("A"),
        _ => None,
    }
}

/// Script of the character closest to position at (ignoring digits, symbols and spaces). Looks at preceding characters first
pub fn nearest_script(text: &str, at: usize) -> Option<&'static str> {
    nearest(text, at, script_sym)
}

/// Whether the cursor is inside right-to-left text (judged by the closest letter on the line)
pub fn rtl_at(text: &str, at: usize) -> bool {
    let ch: Vec<char> = text.chars().collect();
    let at = at.min(ch.len());
    let a = ch[..at].iter().rposition(|c| *c == '\n').map(|i| i + 1).unwrap_or(0);
    let b = ch[at..].iter().position(|c| *c == '\n').map(|i| i + at).unwrap_or(ch.len());
    let line: String = ch[a..b].iter().collect();
    nearest(&line, at - a, |c| if is_rtl(c) { Some(true) } else if c.is_alphanumeric() { Some(false) } else { None }).unwrap_or(false)
}

/// Whether the base direction of the text is right to left (judged by the first letter)
pub fn starts_rtl(text: &str) -> bool {
    text.chars().find(|c| is_rtl(*c) || c.is_alphabetic()).map(is_rtl).unwrap_or(false)
}

fn is_rtl(c: char) -> bool {
    matches!(c as u32, 0x0590..=0x08FF | 0x200F | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFC)
}

fn nearest<T>(text: &str, at: usize, f: impl Fn(char) -> Option<T>) -> Option<T> {
    let ch: Vec<char> = text.chars().collect();
    let at = at.min(ch.len());
    for d in 0..ch.len() {
        if at > d {
            if let Some(s) = f(ch[at - d - 1]) {
                return Some(s);
            }
        }
        if at + d < ch.len() {
            if let Some(s) = f(ch[at + d]) {
                return Some(s);
            }
        }
    }
    None
}

/// Linux (X11): current keyboard state = (CapsLock, layout name, variant). The name is empty if the layout is unknown
#[cfg(not(any(windows, target_os = "linux")))]
pub fn x_keyboard() -> Option<(bool, String, String)> {
    None
}

#[cfg(target_os = "linux")]
pub fn x_keyboard() -> Option<(bool, String, String)> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};
    type Conn = (x11rb::rust_connection::RustConnection, u32, u32);
    static CONN: std::sync::Mutex<Option<Option<Conn>>> = std::sync::Mutex::new(None);
    let mut g = CONN.lock().ok()?;
    let conn = g.get_or_insert_with(|| {
        let (c, n) = x11rb::connect(None).ok()?;
        let root = c.setup().roots[n].root;
        let atom = c.intern_atom(false, b"_XKB_RULES_NAMES").ok()?.reply().ok()?.atom;
        Some((c, root, atom))
    });
    let (c, root, atom) = conn.as_ref()?;
    let ask = c.query_pointer(*root).ok()?;
    let names = c.get_property(false, *root, *atom, AtomEnum::STRING, 0, 256).ok()?;
    let mask = u16::from(ask.reply().ok()?.mask);
    let caps = mask & u16::from(x11rb::protocol::xproto::KeyButMask::LOCK) != 0;
    // The active layout number is in bits 13-14
    let group = (mask >> 13 & 3) as usize;
    let v = names.reply().map(|r| r.value).unwrap_or_default();
    let (layout, variant) = rules_names(&v, group);
    Some((caps, layout, variant))
}

/// Layout and variant number `group` from _XKB_RULES_NAMES = "rules\0model\0layouts\0variants\0options\0"
#[cfg(any(target_os = "linux", test))]
fn rules_names(v: &[u8], group: usize) -> (String, String) {
    let s = String::from_utf8_lossy(v).to_string();
    let part: Vec<&str> = s.split('\0').collect();
    let nth = |i: usize| part.get(i).and_then(|l| l.split(',').nth(group)).unwrap_or("").trim().to_string();
    (nth(2), nth(3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_menu_language_has_its_own_sign() {
        // (UI language, Windows language id, Linux layout, expected symbol)
        let t: &[(&str, u16, &str, &str)] = &[
            ("ko", 0x0412, "", "ㄱ"), ("en", 0x0409, "", "A"), ("ja", 0x0411, "", "あ"), ("zh", 0x0804, "", "中"), ("zh-TW", 0x0404, "", "中"),
            ("es", 0x0c0a, "es", "ES"), ("fr", 0x040c, "fr", "FR"), ("de", 0x0407, "de", "DE"), ("it", 0x0410, "it", "IT"), ("pt", 0x0416, "br", "PT"),
            ("ru", 0x0419, "ru", "Я"), ("tr", 0x041f, "tr", "TR"), ("vi", 0x042a, "vn", "Ư"), ("th", 0x041e, "th", "ก"), ("id", 0x0421, "id", "ID"),
            ("hi", 0x0439, "in", "अ"), ("ar", 0x0401, "ara", "ع"),
        ];
        for (code, _) in crate::i18n::LANGS {
            let (_, id, xkb, want) = t.iter().find(|x| x.0 == *code).unwrap_or_else(|| panic!("{code} missing"));
            assert_eq!(lang_sym(*id, true, 1), *want, "{code}");
            if !xkb.is_empty() {
                assert_eq!(xkb_sym(xkb, ""), Some(*want), "{code}");
            }
        }
        // A when the IME is in Latin mode
        for id in [0x0412, 0x0411, 0x0804, 0x0404] {
            assert_eq!(lang_sym(id, true, 0), "A");
        }
        assert_eq!(lang_sym(0x0411, true, 3), "ア");
        assert_eq!(xkb_sym("us", ""), None);
        assert_eq!(xkb_sym("in", "tam"), Some("அ"));
    }

    #[test]
    fn caps_and_direction() {
        assert_eq!(label("A", false), "a");
        assert_eq!(label("DE", false), "de");
        assert_eq!(label("Я", true), "Я");
        assert_eq!(label("Я", false), "я");
        assert_eq!(label("ㄱ", false), "ㄱ");
        assert_eq!(label("Ａ", false), "Ａ");
        assert!(rtl_at("abc\nمرحبا", 6));
        assert!(!rtl_at("abc\nمرحبا", 2));
        assert!(starts_rtl("- 1. مرحبا abc"));
        assert!(!starts_rtl("abc مرحبا"));
        assert_eq!(rules_names(b"evdev\0pc105\0us,de,in\0,,tam\0\0", 2), ("in".to_string(), "tam".to_string()));
        assert_eq!(nearest_script("được 12", 7), Some("A"));
        assert_eq!(nearest_script("đ", 1), Some("Ư"));
    }
}
