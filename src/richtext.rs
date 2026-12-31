//! Per-character body styles (text color, size). Stored compactly as runs of equal style
use serde::{Deserialize, Serialize};

/// (text color index, text size index, decoration: 1 = bold, 2 = italic)
pub type St = (u8, u8, u8);

pub const BOLD: u8 = 1;
pub const ITALIC: u8 = 2;

fn is_zero(v: &u8) -> bool {
    *v == 0
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Run {
    /// Number of characters
    pub n: u32,
    /// Text color index (TEXT_COLORS)
    pub c: u8,
    /// Text size index (FONT_SIZES)
    pub s: u8,
    /// Decoration (bold/italic). Not saved when 0 (same shape as old files)
    #[serde(default, skip_serializing_if = "is_zero")]
    pub f: u8,
}

/// Expand the runs into per-character styles. Missing characters get the default style
pub fn expand(runs: &[Run], len: usize, base: St) -> Vec<St> {
    let mut v = Vec::with_capacity(len);
    for r in runs {
        for _ in 0..r.n {
            if v.len() >= len {
                break;
            }
            v.push((r.c, r.s, r.f));
        }
    }
    while v.len() < len {
        v.push(base);
    }
    v
}

pub fn compress(v: &[St], base: St) -> Vec<Run> {
    // Not saved if everything has the default style
    if v.iter().all(|x| *x == base) {
        return vec![];
    }
    let mut out: Vec<Run> = vec![];
    for st in v {
        match out.last_mut() {
            Some(r) if (r.c, r.s, r.f) == *st => r.n += 1,
            _ => out.push(Run { n: 1, c: st.0, s: st.1, f: st.2 }),
        }
    }
    out
}

/// Adjust the style list when the text changed from old to new.
/// New characters take the `insert` style (if given) or that of the previous character (or the next one).
/// Returns: (changed position, number of new characters)
pub fn sync(old: &str, new: &str, styles: &mut Vec<St>, insert: Option<St>, base: St) -> (usize, usize) {
    let a: Vec<char> = old.chars().collect();
    let b: Vec<char> = new.chars().collect();
    if styles.len() != a.len() {
        styles.resize(a.len(), base);
    }
    let pre = a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count();
    let max_suf = a.len().min(b.len()) - pre;
    let suf = a.iter().rev().zip(b.iter().rev()).take(max_suf).take_while(|(x, y)| x == y).count();
    let removed = a.len() - pre - suf;
    let added = b.len() - pre - suf;
    let inherit = insert.unwrap_or_else(|| {
        if pre > 0 {
            styles[pre - 1]
        } else if pre + removed < styles.len() {
            styles[pre + removed]
        } else {
            base
        }
    });
    styles.splice(pre..pre + removed, std::iter::repeat_n(inherit, added));
    (pre, added)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let v = vec![(0, 1, 0), (0, 1, 0), (2, 3, 0), (2, 3, 0), (0, 1, 0)];
        let r = compress(&v, (0, 1, 0));
        assert_eq!(r.len(), 3);
        assert_eq!(expand(&r, 5, (0, 1, 0)), v);
        assert!(compress(&[(0, 1, 0), (0, 1, 0)], (0, 1, 0)).is_empty());
    }

    #[test]
    fn typing_inherits_previous() {
        let mut st = vec![(1, 1, 0), (1, 1, 0), (2, 2, 0)];
        sync("abc", "abXc", &mut st, None, (0, 1, 0));
        assert_eq!(st, vec![(1, 1, 0), (1, 1, 0), (1, 1, 0), (2, 2, 0)]);
        // Inserted at the very front: follow the next character
        sync("abXc", "Zab Xc", &mut st, None, (0, 1, 0));
        assert_eq!(st[0], (1, 1, 0));
    }

    #[test]
    fn pending_style_and_delete() {
        let mut st = vec![(0, 1, 0); 3];
        sync("abc", "abc!!", &mut st, Some((3, 2, 0)), (0, 1, 0));
        assert_eq!(&st[3..], &[(3, 2, 0), (3, 2, 0)]);
        sync("abc!!", "ac!!", &mut st, None, (0, 1, 0));
        assert_eq!(st.len(), 4);
        assert_eq!(st[1], (0, 1, 0));
    }

    #[test]
    fn mismatched_length_is_safe() {
        let st = expand(&[Run { n: 100, c: 1, s: 1, f: 0 }], 3, (0, 1, 0));
        assert_eq!(st.len(), 3);
        let st = expand(&[], 3, (2, 2, 0));
        assert_eq!(st, vec![(2, 2, 0); 3]);
    }
}
