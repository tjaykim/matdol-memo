//! UI translation (Korean source text → chosen language). Choosing a language in the settings applies at once.
//! Text missing from a dictionary falls back to English, then to the Korean source text.
//! To add a language: create i18n_xx.rs (dictionary) and help_xx.rs (help window), then extend LANGS, Lang and the tables (pairs, weekdays) below,
//! help::texts, fonts, and both installers (installer/).
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;

/// Selectable languages: (stored value, name in that language). Same order as Lang
pub const LANGS: &[(&str, &str)] = &[
    ("ko", "한국어"),
    ("en", "English"),
    ("ja", "日本語"),
    ("zh", "简体中文"),
    ("zh-TW", "繁體中文"),
    ("es", "Español"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("it", "Italiano"),
    ("pt", "Português"),
    ("ru", "Русский"),
    ("tr", "Türkçe"),
    ("vi", "Tiếng Việt"),
    ("th", "ไทย"),
    ("id", "Bahasa Indonesia"),
    ("hi", "हिन्दी"),
    ("ar", "العربية"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Ko,
    En,
    Ja,
    Zh,
    ZhTw,
    Es,
    Fr,
    De,
    It,
    Pt,
    Ru,
    Tr,
    Vi,
    Th,
    Id,
    Hi,
    Ar,
}

const ALL: [Lang; 17] = [
    Lang::Ko, Lang::En, Lang::Ja, Lang::Zh, Lang::ZhTw, Lang::Es, Lang::Fr, Lang::De, Lang::It, Lang::Pt, Lang::Ru, Lang::Tr, Lang::Vi, Lang::Th, Lang::Id, Lang::Hi, Lang::Ar,
];

/// Position of English in LANGS: used until a language is known
const EN: u8 = Lang::En as u8;

#[cfg(not(test))]
static LANG: AtomicU8 = AtomicU8::new(EN);
// Tests run several languages in parallel, so per thread
#[cfg(test)]
thread_local!(static LANG_T: AtomicU8 = const { AtomicU8::new(0) });

pub fn set_lang(lang: &str) {
    let n = LANGS.iter().position(|(c, _)| *c == lang).map_or(EN, |n| n as u8);
    #[cfg(not(test))]
    LANG.store(n, Ordering::Relaxed);
    #[cfg(test)]
    LANG_T.with(|l| l.store(n, Ordering::Relaxed));
}

pub fn lang() -> Lang {
    #[cfg(not(test))]
    let n = LANG.load(Ordering::Relaxed);
    #[cfg(test)]
    let n = LANG_T.with(|l| l.load(Ordering::Relaxed));
    ALL[n as usize % ALL.len()]
}

/// Language name (shown in the settings)
pub fn lang_name(code: &str) -> &'static str {
    LANGS.iter().find(|(c, _)| *c == code).map(|(_, n)| *n).unwrap_or("English")
}

pub fn is_en() -> bool {
    lang() == Lang::En
}

type Pairs = &'static [(&'static str, &'static str)];
type Dict = HashMap<&'static str, &'static str>;

fn pairs(l: Lang) -> Pairs {
    match l {
        Lang::Ko => &[],
        Lang::En => crate::i18n_en::PAIRS,
        Lang::Ja => crate::i18n_ja::PAIRS,
        Lang::Zh => crate::i18n_zh::PAIRS,
        Lang::ZhTw => crate::i18n_tw::PAIRS,
        Lang::Es => crate::i18n_es::PAIRS,
        Lang::Fr => crate::i18n_fr::PAIRS,
        Lang::De => crate::i18n_de::PAIRS,
        Lang::It => crate::i18n_it::PAIRS,
        Lang::Pt => crate::i18n_pt::PAIRS,
        Lang::Ru => crate::i18n_ru::PAIRS,
        Lang::Tr => crate::i18n_tr::PAIRS,
        Lang::Vi => crate::i18n_vi::PAIRS,
        Lang::Th => crate::i18n_th::PAIRS,
        Lang::Id => crate::i18n_id::PAIRS,
        Lang::Hi => crate::i18n_hi::PAIRS,
        Lang::Ar => crate::i18n_ar::PAIRS,
    }
}

/// Weekday names starting from Monday
pub fn weekdays() -> [&'static str; 7] {
    match lang() {
        Lang::Ko => ["월", "화", "수", "목", "금", "토", "일"],
        Lang::En => ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
        Lang::Ja => ["月", "火", "水", "木", "金", "土", "日"],
        Lang::Zh => ["周一", "周二", "周三", "周四", "周五", "周六", "周日"],
        Lang::Es => ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"],
        Lang::ZhTw => crate::i18n_tw::WD,
        Lang::Fr => crate::i18n_fr::WD,
        Lang::De => crate::i18n_de::WD,
        Lang::It => crate::i18n_it::WD,
        Lang::Pt => crate::i18n_pt::WD,
        Lang::Ru => crate::i18n_ru::WD,
        Lang::Tr => crate::i18n_tr::WD,
        Lang::Vi => crate::i18n_vi::WD,
        Lang::Th => crate::i18n_th::WD,
        Lang::Id => crate::i18n_id::WD,
        Lang::Hi => crate::i18n_hi::WD,
        Lang::Ar => crate::i18n_ar::WD,
    }
}

/// Sample letter shown on the text size buttons
pub fn sample() -> &'static str {
    match lang() {
        Lang::Ko => "가",
        Lang::Ja => "あ",
        Lang::Zh | Lang::ZhTw => "字",
        Lang::Ru => "Я",
        Lang::Th => "ก",
        Lang::Hi => "अ",
        Lang::Ar => "ع",
        _ => "A",
    }
}

/// Dictionaries are built on first use and kept
fn dict(l: Lang) -> &'static Dict {
    static D: Mutex<[Option<&'static Dict>; ALL.len()]> = Mutex::new([None; ALL.len()]);
    let mut d = D.lock().unwrap_or_else(|e| e.into_inner());
    d[l as usize].get_or_insert_with(|| Box::leak(Box::new(pairs(l).iter().copied().collect())))
}

/// Korean source text → current language. Falls back to English, then to the source text
pub fn tr(ko: &'static str) -> &'static str {
    let l = lang();
    if l == Lang::Ko {
        return ko;
    }
    if let Some(t) = dict(l).get(ko) {
        return t;
    }
    dict(Lang::En).get(ko).copied().unwrap_or(ko)
}

/// Translate a sentence with {} placeholders: fills in args in order
pub fn trf(ko: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    let t = tr(ko);
    let mut out = String::new();
    let mut it = args.iter();
    let mut rest = t;
    while let Some(i) = rest.find("{}") {
        out.push_str(&rest[..i]);
        if let Some(a) = it.next() {
            out.push_str(&a.to_string());
        }
        rest = &rest[i + 2..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionaries_are_complete() {
        for (i, (code, _)) in LANGS.iter().enumerate() {
            set_lang(code);
            assert_eq!(lang() as usize, i, "{code}");
            assert_eq!(weekdays().len(), 7);
            if i < 2 {
                continue;
            }
            let d = dict(ALL[i]);
            for (ko, en) in crate::i18n_tw::PAIRS.iter().filter_map(|(k, _)| dict(Lang::En).get(k).map(|e| (*k, *e))) {
                let t = d.get(ko).unwrap_or_else(|| panic!("{code}: missing {ko}"));
                assert_eq!(t.matches("{}").count(), en.matches("{}").count(), "{code}: {ko}");
            }
        }
        set_lang("ko");
    }
}
