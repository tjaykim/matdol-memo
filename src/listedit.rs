//! Automatic lists: "- " at a line start becomes a bullet, with a fixed bullet per level.
//! "1. " starts a numbered list. Enter = new item, Shift+Enter = line break within the item,
//! Tab / Shift+Tab = one level down/up (Shift+Tab at the top level = plain text)

pub const INDENT: usize = 2;
/// Bullets per level (1 •, 2 –, 3 ·, 4 ▪, then repeating)
pub const BULLETS: [char; 4] = ['•', '–', '·', '▪'];
/// To-do checkbox (empty / checked)
pub const TODO_OPEN: char = '☐';
pub const TODO_DONE: char = '☑';
/// This character + space at a line start = bullet
pub const BULLET_KEYS: [char; 4] = ['-', '*', '=', '+'];
/// This character + space at a line start = to-do checkbox
pub const TODO_KEYS: [char; 3] = ['`', '\'', ';'];

/// Marks 'the next line within the same item' created by Shift+Enter (an invisible character).
/// Lets the line be shown aligned with the item text without adding spaces
pub const CONT: char = '\u{2063}';

pub fn is_todo(c: char) -> bool {
    c == TODO_OPEN || c == TODO_DONE
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ListKey {
    Enter,
    ShiftEnter,
    Tab,
    ShiftTab,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    None,
    Bullet,
    Number,
    Todo,
}

pub fn bullet_for(indent: usize) -> char {
    BULLETS[(indent / INDENT) % BULLETS.len()]
}

/// Line analysis: (indent, marker length, kind)
fn parse(line: &[char]) -> (usize, usize, Kind) {
    let indent = line.iter().take_while(|c| **c == ' ').count();
    let rest = &line[indent..];
    if rest.len() >= 2 && BULLETS.contains(&rest[0]) && rest[1] == ' ' {
        return (indent, 2, Kind::Bullet);
    }
    if rest.len() >= 2 && is_todo(rest[0]) && rest[1] == ' ' {
        return (indent, 2, Kind::Todo);
    }
    let digits = rest.iter().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 && rest.len() >= digits + 2 && rest[digits] == '.' && rest[digits + 1] == ' ' {
        return (indent, digits + 2, Kind::Number);
    }
    (indent, 0, Kind::None)
}

fn lines_of(text: &[char]) -> Vec<(usize, usize)> {
    let mut out = vec![];
    let mut start = 0;
    for (i, c) in text.iter().enumerate() {
        if *c == '\n' {
            out.push((start, i));
            start = i + 1;
        }
    }
    out.push((start, text.len()));
    out
}

/// The item the cursor line belongs to: (indent, marker length, kind). None if not a list
fn is_cont(line: &[char]) -> bool {
    line.first() == Some(&CONT)
}

fn owner(t: &[char], lines: &[(usize, usize)], li: usize) -> Option<(usize, usize, Kind)> {
    let (s, e) = lines[li];
    let (ind, ml, k) = parse(&t[s..e]);
    if k != Kind::None {
        return Some((ind, ml, k));
    }
    if ind == 0 && !is_cont(&t[s..e]) {
        return None;
    }
    // On an indented continuation line, find the item above
    for k in (0..li).rev() {
        let (s, e) = lines[k];
        if s == e {
            return None;
        }
        let (ind2, ml2, kind2) = parse(&t[s..e]);
        if kind2 != Kind::None {
            return Some((ind2, ml2, kind2));
        }
        if ind2 == 0 && !is_cont(&t[s..e]) {
            return None;
        }
    }
    None
}

/// (line start, text start) of the cursor line. Text start = right after the indent and bullet (or continuation mark).
/// None if neither a list nor a continuation line. Used so Home goes to the first character rather than before the bullet
pub fn content_start(text: &str, cursor: usize) -> Option<(usize, usize)> {
    let t: Vec<char> = text.chars().collect();
    let cursor = cursor.min(t.len());
    let lines = lines_of(&t);
    let li = t[..cursor].iter().filter(|c| **c == '\n').count();
    let (s, e) = lines[li];
    let line = &t[s..e];
    let (ind, ml, k) = parse(line);
    if k != Kind::None {
        return Some((s, s + ind + ml));
    }
    if is_cont(line) {
        let n = line.iter().take_while(|c| **c == CONT || **c == ' ').count();
        return Some((s, s + n));
    }
    None
}

/// Whether the cursor is in a list (decides whether to intercept Tab)
pub fn in_list(text: &str, cursor: usize) -> bool {
    let t: Vec<char> = text.chars().collect();
    let cursor = cursor.min(t.len());
    let lines = lines_of(&t);
    let li = t[..cursor].iter().filter(|c| **c == '\n').count();
    owner(&t, &lines, li).is_some()
}

fn line_marker(kind: Kind, indent: usize) -> String {
    match kind {
        Kind::Number => "1. ".into(),
        Kind::Todo => format!("{TODO_OPEN} "),
        _ => format!("{} ", bullet_for(indent)),
    }
}

/// Handle one key by list rules. None if not a list (treated as normal input)
pub fn apply(text: &str, cursor: usize, key: ListKey) -> Option<(String, usize)> {
    let mut t: Vec<char> = text.chars().collect();
    let cursor = cursor.min(t.len());
    let lines = lines_of(&t);
    let li = t[..cursor].iter().filter(|c| **c == '\n').count();
    let (mut ls, mut le) = lines[li];
    let (mut indent, mut mlen, mut kind) = parse(&t[ls..le]);
    let own = owner(&t, &lines, li)?;
    // Tab / Shift+Tab on a continuation line (Shift+Enter or indented) apply to its item line
    if matches!(key, ListKey::Tab | ListKey::ShiftTab) && kind == Kind::None {
        if let Some(oi) = (0..li).rev().find(|&k| parse(&t[lines[k].0..lines[k].1]).2 != Kind::None) {
            (ls, le) = lines[oi];
            (indent, mlen, kind) = parse(&t[ls..le]);
        }
    }

    let mut new_cursor = cursor;
    match key {
        ListKey::Enter => {
            let empty_item = kind != Kind::None && le == ls + indent + mlen;
            if empty_item {
                if indent >= INDENT {
                    // Enter on an empty item: one level up
                    return apply(text, cursor, ListKey::ShiftTab);
                }
                // Empty item at the top level: end the list
                t.drain(ls..le);
                new_cursor = ls;
            } else {
                let ins = format!("\n{}{}", " ".repeat(own.0), line_marker(own.2, own.0));
                let n = ins.chars().count();
                t.splice(cursor..cursor, ins.chars());
                new_cursor = cursor + n;
            }
        }
        ListKey::ShiftEnter => {
            // Insert only one invisible continuation mark instead of spaces (indentation is automatic on screen)
            let ins = format!("\n{CONT}");
            let n = ins.chars().count();
            t.splice(cursor..cursor, ins.chars());
            new_cursor = cursor + n;
        }
        ListKey::Tab => {
            t.splice(ls..ls, std::iter::repeat_n(' ', INDENT));
            new_cursor = cursor + INDENT;
            if kind == Kind::Bullet {
                t[ls + indent + INDENT] = bullet_for(indent + INDENT);
            }
        }
        ListKey::ShiftTab => {
            if indent == 0 {
                if kind != Kind::None {
                    // One more level up from the top = plain text
                    t.drain(ls..ls + mlen);
                    new_cursor = cursor.saturating_sub(mlen).max(ls);
                } else {
                    return None;
                }
            } else {
                let rm = indent.min(INDENT);
                t.drain(ls..ls + rm);
                new_cursor = cursor.saturating_sub(rm).max(ls);
                if kind == Kind::Bullet {
                    t[ls + indent - rm] = bullet_for(indent - rm);
                }
            }
        }
    }
    Some(renumber_keep_cursor(t, new_cursor))
}

/// If "- " (or * = +) was just typed at a line start, change it to that level's bullet;
/// "` " (or ' ;) becomes an empty checkbox (to-do).
/// Repeated marker characters ("--", ";;" ...) stay as typed (a space must follow immediately)
pub fn auto_bullet(text: &str, cursor: usize) -> Option<(String, usize)> {
    auto_bullet_from(text, cursor.saturating_sub(1), cursor)
}

/// from..cursor = range of newly entered characters (works when several arrive at once)
pub fn auto_bullet_from(text: &str, from: usize, cursor: usize) -> Option<(String, usize)> {
    let mut t: Vec<char> = text.chars().collect();
    let cursor = cursor.min(t.len());
    let lines = lines_of(&t);
    let li = t[..cursor].iter().filter(|c| **c == '\n').count();
    let (ls, le) = lines[li];
    let indent = t[ls..le].iter().take_while(|c| **c == ' ').count();
    if cursor >= ls + indent + 2 && from <= ls + indent + 1 && le >= ls + indent + 2 && t[ls + indent + 1] == ' ' {
        let k = t[ls + indent];
        if BULLET_KEYS.contains(&k) {
            t[ls + indent] = bullet_for(indent);
            return Some((t.into_iter().collect(), cursor));
        }
        if TODO_KEYS.contains(&k) {
            t[ls + indent] = TODO_OPEN;
            return Some((t.into_iter().collect(), cursor));
        }
    }
    None
}

/// If character position i is a checkbox at a line start (after the indent), return the text with it toggled
pub fn toggle_todo_at(text: &str, i: usize) -> Option<String> {
    let mut t: Vec<char> = text.chars().collect();
    if i >= t.len() || !is_todo(t[i]) || t.get(i + 1) != Some(&' ') {
        return None;
    }
    let mut k = i;
    while k > 0 && t[k - 1] == ' ' {
        k -= 1;
    }
    if k > 0 && t[k - 1] != '\n' {
        return None;
    }
    t[i] = if t[i] == TODO_OPEN { TODO_DONE } else { TODO_OPEN };
    Some(t.into_iter().collect())
}

/// Indent width of a continuation line (in characters): 'indent + marker' length of the item above
fn cont_width(lines: &[&str], li: usize) -> usize {
    for k in (0..li).rev() {
        let l: Vec<char> = lines[k].chars().collect();
        if is_cont(&l) {
            continue;
        }
        let (ind, ml, kind) = parse(&l);
        return if kind == Kind::None { 0 } else { ind + ml };
    }
    0
}

/// Text for pasting into other programs: bullets → "- ", checkboxes → ☐ / ✓, continuation lines → space indentation
pub fn to_plain(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    lines
        .iter()
        .enumerate()
        .map(|(li, l)| {
            if let Some(rest) = l.strip_prefix(CONT) {
                return format!("{}{}", " ".repeat(cont_width(&lines, li)), rest);
            }
            // Count leading blanks (including tabs and no-break spaces) as spaces, and convert bullets even without a following space
            let ind = l.chars().take_while(|c| c.is_whitespace()).count();
            let rest: String = l.chars().skip(ind).collect();
            let mut cs = rest.chars();
            let first = cs.next();
            let tail: String = cs.collect();
            let spaced = tail.is_empty() || tail.starts_with(char::is_whitespace);
            let tail: String = if spaced { tail.chars().skip(if tail.is_empty() { 0 } else { 1 }).collect() } else { tail };
            if !spaced {
                return l.to_string();
            }
            match first {
                Some(b) if BULLETS.contains(&b) => format!("{}- {}", " ".repeat(ind), tail),
                Some(TODO_DONE) => format!("{}✓ {}", " ".repeat(ind), tail),
                Some(TODO_OPEN) => format!("{}☐ {}", " ".repeat(ind), tail),
                _ => l.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        .replace(CONT, "")
}

/// Whether any line of a note is a list item (bullet, number or checkbox)
pub fn has_list(text: &str) -> bool {
    text.split('\n').any(|l| parse_item(l).2 != Kind::None)
}

/// Like `parse`, but an item with no text and no space after the marker ("•") also counts
fn parse_item(line: &str) -> (usize, usize, Kind) {
    let l: Vec<char> = line.chars().collect();
    let r = parse(&l);
    if r.2 == Kind::None && l.last().is_some_and(|c| BULLETS.contains(c) || is_todo(*c)) {
        let (ind, _, k) = parse(&[&l[..], &[' ']].concat());
        return (ind, 1, k);
    }
    r
}

/// HTML for pasting into rich text boxes (the prompt boxes of Claude and ChatGPT, mail, Word):
/// bullets and numbers become real (nested) lists, every other line a paragraph.
/// Checkboxes stay as ☐ / ✓ characters, because most boxes have no checklist of their own
pub fn to_html(text: &str) -> String {
    // Extra spaces are kept with white-space instead of no-break spaces, so the pasted text stays clean
    fn open(tag: &str, t: &str) -> String {
        let keep = t.starts_with(' ') || t.ends_with(' ') || t.contains("  ") || t.contains('\t');
        let style = match (tag == "p", keep) {
            (true, true) => " style=\"margin:0;white-space:pre-wrap\"",
            (true, false) => " style=\"margin:0\"",
            (false, true) => " style=\"white-space:pre-wrap\"",
            (false, false) => "",
        };
        format!("<{tag}{style}>")
    }
    fn esc(t: &str) -> String {
        t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
    }
    fn close_list(out: &mut String, tag: &str) {
        out.push_str("</li></");
        out.push_str(tag);
        out.push('>');
    }

    // Join continuation lines (Shift+Enter) to the line they belong to
    let mut blocks: Vec<Vec<&str>> = vec![];
    for l in text.split('\n') {
        match (l.strip_prefix(CONT), blocks.last_mut()) {
            (Some(rest), Some(b)) => b.push(rest),
            (Some(rest), None) => blocks.push(vec![rest]),
            // Old-style continuation: indented text right below an item
            (None, Some(b)) if l.starts_with(' ') && !l.trim().is_empty() && parse_item(l).2 == Kind::None && parse_item(b[0]).2 != Kind::None => b.push(l.trim_start()),
            _ => blocks.push(vec![l]),
        }
    }
    let mut out = String::new();
    // Open lists: (indent, tag). The last <li> of each is still open
    let mut stack: Vec<(usize, &str)> = vec![];
    for b in &blocks {
        let (ind, ml, kind) = parse_item(b[0]);
        let first: String = b[0].chars().skip(if kind == Kind::None { 0 } else { ind + ml }).collect();
        let mut lines = vec![first];
        lines.extend(b[1..].iter().map(|x| x.to_string()));
        let marker: String = b[0].chars().skip(ind).take(ml).collect();
        if kind == Kind::Todo {
            lines[0] = format!("{} {}", if marker.starts_with(TODO_DONE) { '✓' } else { TODO_OPEN }, lines[0]);
        }
        let raw = lines.join("\n");
        let body = lines.iter().map(|x| esc(&x.replace(CONT, ""))).collect::<Vec<_>>().join("<br>");

        while stack.last().is_some_and(|x| kind == Kind::None || x.0 > ind) {
            let (_, tag) = stack.pop().unwrap();
            close_list(&mut out, tag);
        }
        // A checkbox is a list item only inside a bullet or numbered list
        if kind == Kind::None || kind == Kind::Todo && !stack.iter().any(|x| x.0 < ind) {
            while let Some((_, tag)) = stack.pop() {
                close_list(&mut out, tag);
            }
            let lead = if kind == Kind::Todo { " ".repeat(ind) } else { String::new() };
            out.push_str(&open("p", &format!("{lead}{raw}")));
            out.push_str(&lead);
            // An empty paragraph needs a <br> to keep its height
            out.push_str(if raw.is_empty() { "<br>" } else { &body });
            out.push_str("</p>");
            continue;
        }
        let tag = if kind == Kind::Number { "ol" } else { "ul" };
        match stack.last() {
            Some((i, t)) if *i == ind && *t == tag => out.push_str("</li>"),
            top => {
                if top.is_some_and(|x| x.0 == ind) {
                    let (_, t) = stack.pop().unwrap();
                    close_list(&mut out, t);
                }
                let n = marker.trim_end().trim_end_matches('.').parse::<u32>().unwrap_or(1);
                out.push_str(&if kind == Kind::Number && n != 1 { format!("<ol start=\"{n}\">") } else { format!("<{tag}>") });
                stack.push((ind, tag));
            }
        }
        out.push_str(&open("li", &raw));
        out.push_str(&body);
    }
    while let Some((_, tag)) = stack.pop() {
        close_list(&mut out, tag);
    }
    out
}

/// Prefix used to indent a continuation line (for layout): e.g. "  • " of the item above
pub fn cont_prefix(text_before: &str) -> String {
    let lines: Vec<&str> = text_before.split('\n').collect();
    // text_before is the text right up to the continuation line (ending in '\n')
    let li = lines.len().saturating_sub(1);
    for k in (0..li).rev() {
        let l: Vec<char> = lines[k].chars().collect();
        if is_cont(&l) {
            continue;
        }
        let (ind, ml, kind) = parse(&l);
        return if kind == Kind::None { String::new() } else { l[..ind + ml].iter().collect() };
    }
    String::new()
}

/// Backspace at the start of a continuation line removes the newline (with the continuation mark and indent) at once, joining the line above
pub fn backspace(text: &str, cursor: usize) -> Option<(String, usize)> {
    let mut t: Vec<char> = text.chars().collect();
    let cursor = cursor.min(t.len());
    if cursor >= 2 && t[cursor - 1] == CONT && t[cursor - 2] == '\n' {
        t.drain(cursor - 2..cursor);
        return Some((t.into_iter().collect(), cursor - 2));
    }
    // Old-style continuation line (aligned with spaces): only spaces before the cursor and it belongs to the item above
    let lines = lines_of(&t);
    let li = t[..cursor].iter().filter(|c| **c == '\n').count();
    let (ls, le) = lines[li];
    if li == 0 || cursor == ls {
        return None;
    }
    let (ind, ml, kind) = parse(&t[ls..le]);
    // Backspace at the first character of a list item: remove the bullet too and join the line above
    // (on the first line only the bullet is removed, leaving plain text)
    if kind != Kind::None && cursor == ls + ind + ml {
        if li == 0 {
            t.drain(ls..cursor);
            return Some(renumber_keep_cursor(t, ls));
        }
        t.drain(ls - 1..cursor);
        return Some(renumber_keep_cursor(t, ls - 1));
    }
    if kind == Kind::None && cursor == ls + ind && ind > 0 {
        if let Some((oi, oml, _)) = owner(&t, &lines, li) {
            if ind == oi + oml {
                t.drain(ls - 1..cursor);
                return Some((t.into_iter().collect(), ls - 1));
            }
        }
    }
    None
}

/// Delete at a line end when the next line is a continuation: remove the newline and continuation mark at once
pub fn delete_forward(text: &str, cursor: usize) -> Option<(String, usize)> {
    let mut t: Vec<char> = text.chars().collect();
    if cursor + 1 < t.len() && t[cursor] == '\n' && t[cursor + 1] == CONT {
        t.drain(cursor..cursor + 2);
        return Some((t.into_iter().collect(), cursor));
    }
    // When Delete at a line end pulls up the next list item, skip its bullet (and indent)
    if cursor < t.len() && t[cursor] == '\n' {
        let ns = cursor + 1;
        let ne = t[ns..].iter().position(|c| *c == '\n').map(|k| ns + k).unwrap_or(t.len());
        let (ind, ml, kind) = parse(&t[ns..ne]);
        if kind != Kind::None {
            t.drain(cursor..ns + ind + ml);
            return Some(renumber_keep_cursor(t, cursor));
        }
    }
    None
}

/// Pasted text to note format: "- " "* " at a line start → bullet, "✓ " → checked checkbox
pub fn from_plain(text: &str) -> String {
    text.split('\n')
        .map(|l| {
            let ind = l.chars().take_while(|c| *c == ' ').count();
            let rest: String = l.chars().skip(ind).collect();
            if let Some(r) = rest.strip_prefix("- ").or_else(|| rest.strip_prefix("* ")) {
                format!("{}{} {}", " ".repeat(ind), bullet_for(ind), r)
            } else if let Some(r) = rest.strip_prefix("✓ ").or_else(|| rest.strip_prefix("✔ ")) {
                format!("{}{TODO_DONE} {}", " ".repeat(ind), r)
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn renumber_keep_cursor(t: Vec<char>, cursor: usize) -> (String, usize) {
    // Numbers of earlier lines are unaffected by later ones, so only account for the number length change on the cursor line
    let cur_line = t[..cursor].iter().filter(|c| **c == '\n').count();
    let lines = lines_of(&t);
    let (s0, e0) = lines[cur_line];
    let (ind0, before_len, _) = parse(&t[s0..e0]);
    let col = cursor - s0;
    let t2 = renumber(&t);
    let lines2 = lines_of(&t2);
    let (s, e) = lines2[cur_line];
    let (_, after_len, _) = parse(&t2[s..e]);
    let col = if col >= ind0 + before_len { col + after_len - before_len } else { col };
    (t2.into_iter().collect(), (s + col).min(e))
}

/// Renumber numbered lists from 1 per level
pub fn renumber(t: &[char]) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(t.len() + 8);
    let mut stack: Vec<(usize, usize)> = vec![];
    let lines = lines_of(t);
    for (k, (s, e)) in lines.iter().enumerate() {
        let line = &t[*s..*e];
        let (ind, ml, kind) = parse(line);
        if kind == Kind::Number {
            while stack.last().map(|x| x.0 > ind).unwrap_or(false) {
                stack.pop();
            }
            let n = match stack.last_mut() {
                Some(top) if top.0 == ind => {
                    top.1 += 1;
                    top.1
                }
                _ => {
                    stack.push((ind, 1));
                    1
                }
            };
            out.extend(std::iter::repeat_n(' ', ind));
            out.extend(format!("{n}. ").chars());
            out.extend(&line[ind + ml..]);
        } else {
            if line.is_empty() || (ind == 0 && kind == Kind::None && !is_cont(line)) {
                stack.clear();
            }
            out.extend(line);
        }
        if k + 1 < lines.len() {
            out.push('\n');
        }
    }
    out
}

/// Convert old (v0.3) "- " lists to bullets (for data migration)
pub fn migrate_dashes(text: &str) -> String {
    text.split('\n')
        .map(|l| {
            let ind = l.chars().take_while(|c| *c == ' ').count();
            let rest: String = l.chars().skip(ind).collect();
            match rest.strip_prefix("- ") {
                Some(r) => format!("{}{} {}", " ".repeat(ind), bullet_for(ind), r),
                None => l.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// For Markdown export: bullets to "- "
pub fn to_markdown_line(line: &str) -> String {
    if let Some(rest) = line.strip_prefix(CONT) {
        return format!("  {rest}");
    }
    let ind = line.chars().take_while(|c| *c == ' ').count();
    let rest: String = line.chars().skip(ind).collect();
    let mut cs = rest.chars();
    match (cs.next(), cs.next()) {
        (Some(b), Some(' ')) if BULLETS.contains(&b) => format!("{}- {}", " ".repeat(ind), &rest[b.len_utf8() + 1..]),
        (Some(TODO_OPEN), Some(' ')) => format!("{}- [ ] {}", " ".repeat(ind), &rest[TODO_OPEN.len_utf8() + 1..]),
        (Some(TODO_DONE), Some(' ')) => format!("{}- [x] {}", " ".repeat(ind), &rest[TODO_DONE.len_utf8() + 1..]),
        _ => line.to_string(),
    }
}

/// First line without its list marker
pub fn strip_marker(line: &str) -> &str {
    let l = line.trim_start();
    let mut cs = l.chars();
    if let (Some(b), Some(' ')) = (cs.next(), cs.next()) {
        if BULLETS.contains(&b) || b == '-' || is_todo(b) {
            return &l[b.len_utf8() + 1..];
        }
    }
    let digits = l.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 && l[digits..].starts_with(". ") {
        return &l[digits + 2..];
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;
    use ListKey::*;

    #[test]
    fn content_start_skips_marker() {
        let t = "plain\n  – sub item\n1. one";
        assert_eq!(content_start(t, 2), None);
        assert_eq!(content_start(t, 9), Some((6, 10)));
        assert_eq!(content_start(t, 22), Some((19, 22)));
    }

    #[test]
    fn dash_becomes_bullet() {
        assert_eq!(auto_bullet("- ", 2), Some(("• ".into(), 2)));
        assert_eq!(auto_bullet("a\n  - ", 6), Some(("a\n  – ".into(), 6)));
        assert_eq!(auto_bullet("a - b", 4), None);
        assert_eq!(auto_bullet("= ", 2), Some(("• ".into(), 2)));
        assert_eq!(auto_bullet("x\n+ ", 4), Some(("x\n• ".into(), 4)));
    }

    #[test]
    fn enter_continues_with_same_bullet() {
        let (t, c) = apply("• 사과", 4, Enter).unwrap();
        assert_eq!(t, "• 사과\n• ");
        assert_eq!(c, 7);
    }

    #[test]
    fn plain_text_untouched() {
        assert_eq!(apply("그냥 글", 4, Enter), None);
        assert_eq!(apply("그냥 글", 4, Tab), None);
        assert!(!in_list("그냥 글", 2));
        assert!(in_list("• a", 2));
    }

    #[test]
    fn tab_changes_bullet_per_level() {
        let (t, c) = apply("• a\n• ", 6, Tab).unwrap();
        assert_eq!(t, "• a\n  – ");
        assert_eq!(c, 8);
        let (t2, _) = apply(&t, c, Tab).unwrap();
        assert_eq!(t2, "• a\n    · ");
        let (t3, c3) = apply(&t2, 10, ShiftTab).unwrap();
        assert_eq!(t3, "• a\n  – ");
        let (t4, c4) = apply(&t3, c3, ShiftTab).unwrap();
        assert_eq!(t4, "• a\n• ");
        // One more level up from the top = plain text
        let (t5, c5) = apply(&t4, c4, ShiftTab).unwrap();
        assert_eq!(t5, "• a\n");
        assert_eq!(c5, 4);
    }

    #[test]
    fn shift_enter_continuation() {
        let (t, c) = apply("• 사과", 4, ShiftEnter).unwrap();
        assert_eq!(t, "• 사과\n\u{2063}");
        assert_eq!(c, 6);
        let (t2, _) = apply(&(t.clone() + "빨강"), c + 2, Enter).unwrap();
        assert_eq!(t2, "• 사과\n\u{2063}빨강\n• ");
        // One Backspace joins the line above
        assert_eq!(backspace(&(t.clone() + "빨강"), c), Some(("• 사과빨강".into(), 4)));
        assert_eq!(delete_forward(&(t.clone() + "빨강"), 4), Some(("• 사과빨강".into(), 4)));
        // Old continuation lines with spaces too
        assert_eq!(backspace("• 사과\n  빨강", 7), Some(("• 사과빨강".into(), 4)));
        assert_eq!(backspace("그냥\n  글", 5), None);
        // To other programs: indentation with spaces
        assert_eq!(to_plain("  – 사과\n\u{2063}빨강"), "  - 사과\n    빨강");
        assert_eq!(cont_prefix("x\n  – 사과\n"), "  – ");
        // Continuation lines do not break numbered lists
        assert_eq!(renumber(&"1. a\n\u{2063}b\n1. c".chars().collect::<Vec<_>>()).iter().collect::<String>(), "1. a\n\u{2063}b\n2. c");
    }

    #[test]
    fn empty_item_enter() {
        assert_eq!(apply("• a\n  – ", 8, Enter).unwrap().0, "• a\n• ");
        assert_eq!(apply("• a\n• ", 6, Enter).unwrap().0, "• a\n");
    }

    #[test]
    fn numbers() {
        let (t, c) = apply("1. a", 4, Enter).unwrap();
        assert_eq!((t.as_str(), c), ("1. a\n2. ", 8));
        let (t2, c2) = apply(&t, c, Tab).unwrap();
        assert_eq!((t2.as_str(), c2), ("1. a\n  1. ", 10));
    }

    #[test]
    fn todo_and_literal() {
        assert_eq!(auto_bullet("* ", 2), Some(("• ".into(), 2)));
        assert_eq!(auto_bullet("; ", 2), Some(("☐ ".into(), 2)));
        assert_eq!(auto_bullet("x\n' ", 4), Some(("x\n☐ ".into(), 4)));
        assert_eq!(auto_bullet("` ", 2), Some(("☐ ".into(), 2)));
        // Typed repeatedly: stays as is
        assert_eq!(auto_bullet("-- ", 3), None);
        assert_eq!(auto_bullet(";; ", 3), None);
        // "; buy" arriving at once
        assert_eq!(auto_bullet_from("; buy", 0, 5), Some(("☐ buy".into(), 5)));
        assert_eq!(auto_bullet_from(";; buy", 0, 6), None);
        // Tab on a continuation line moves its item down a level
        let (t, c) = apply("• a\n\u{2063}b", 6, Tab).unwrap();
        assert_eq!(t, "  – a\n\u{2063}b");
        assert_eq!(c, 8);
        let (t, _) = apply(&t, 8, ShiftTab).unwrap();
        assert_eq!(t, "• a\n\u{2063}b");
        // Enter on a to-do = new empty checkbox; Tab keeps the checkbox
        let (t, c) = apply("☑ 우유", 4, Enter).unwrap();
        assert_eq!((t.as_str(), c), ("☑ 우유\n☐ ", 7));
        assert_eq!(apply(&t, c, Tab).unwrap().0, "☑ 우유\n  ☐ ");
        assert_eq!(toggle_todo_at("a\n  ☐ b", 4).unwrap(), "a\n  ☑ b");
        assert_eq!(toggle_todo_at("a ☐ b", 2), None);
        assert_eq!(to_plain("• a\n  – b\n☐ c\n☑ d"), "- a\n  - b\n☐ c\n✓ d");
        assert_eq!(from_plain("- a\n  - b\n✓ d"), "• a\n  – b\n☑ d");
        assert_eq!(to_markdown_line("☑ d"), "- [x] d");
    }

    #[test]
    fn html_lists() {
        assert!(!has_list("그냥 글\n- 직접 친 줄"));
        assert!(has_list("a\n  – b"));
        assert_eq!(
            to_html("제목\n• a\n  – b\n  – c\n• d <x>\n\n끝"),
            "<p style=\"margin:0\">제목</p><ul><li>a<ul><li>b</li><li>c</li></ul></li><li>d &lt;x&gt;</li></ul><p style=\"margin:0\"><br></p><p style=\"margin:0\">끝</p>"
        );
        // Shift+Enter stays within the item; numbers keep their start; a list of another kind starts anew
        assert_eq!(to_html("3. a\n\u{2063}b\n4. c\n• d"), "<ol start=\"3\"><li>a<br>b</li><li>c</li></ol><ul><li>d</li></ul>");
        assert_eq!(to_html("• a\n  b\nc"), "<ul><li>a<br>b</li></ul><p style=\"margin:0\">c</p>");
        // A selection that starts inside a deeper level, and an item with no text
        assert_eq!(to_html("    · a\n  – b\n•"), "<ul><li>a</li></ul><ul><li>b</li></ul><ul><li></li></ul>");
        // Checkboxes: characters on their own, items inside a list
        assert_eq!(to_html("☐ a\n☑ b"), "<p style=\"margin:0\">☐ a</p><p style=\"margin:0\">✓ b</p>");
        assert_eq!(to_html("• a\n  ☐ b\n  ☑ c\n• d"), "<ul><li>a<ul><li>☐ b</li><li>✓ c</li></ul></li><li>d</li></ul>");
    }

    #[test]
    fn helpers() {
        assert_eq!(migrate_dashes("- a\n  - b\nc"), "• a\n  – b\nc");
        assert_eq!(to_markdown_line("  – b"), "  - b");
        assert_eq!(strip_marker("• 사과"), "사과");
        assert_eq!(strip_marker("12. 배"), "배");
    }

    #[test]
    fn merge_items_skips_marker() {
        let t = "• 하나\n• 둘\n• 셋";
        // Delete at end of first item
        let (r, c) = delete_forward(t, 4).unwrap();
        assert_eq!(r, "• 하나둘\n• 셋");
        assert_eq!(c, 4);
        // Backspace at first char of second item
        let (r, c) = backspace(t, 7).unwrap();
        assert_eq!(r, "• 하나둘\n• 셋");
        assert_eq!(c, 4);
        let n = "1. a\n2. b\n3. c";
        let (r, _) = backspace(n, 8).unwrap();
        assert_eq!(r, "1. ab\n2. c");
        let (r, _) = delete_forward("x\n  – y", 1).unwrap();
        assert_eq!(r, "xy");
    }
}
