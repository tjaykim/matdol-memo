//! Put several formats on the Windows clipboard at once (text + HTML + image + image file list).
//! The receiving program picks a format it can use:
//! - Notepad etc.: plain text
//! - Word, mail: HTML (images inside the text)
//! - Paint, input boxes in browsers/Claude: an image (PNG/DIB) or an image file list (CF_HDROP)
#![cfg(windows)]

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

const CF_UNICODETEXT: u32 = 13;
const CF_DIB: u32 = 8;
const CF_HDROP: u32 = 15;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn put(format: u32, bytes: &[u8]) -> bool {
    let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1));
    if h.is_null() {
        return false;
    }
    let p = GlobalLock(h) as *mut u8;
    if p.is_null() {
        return false;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
    GlobalUnlock(h);
    !SetClipboardData(format, h as HANDLE).is_null()
}

/// Windows "HTML Format" (CF_HTML): byte offsets must be written in the header
fn cf_html(fragment: &str) -> Vec<u8> {
    let head = "Version:0.9\r\nStartHTML:0000000000\r\nEndHTML:0000000000\r\nStartFragment:0000000000\r\nEndFragment:0000000000\r\n";
    let pre = "<html><body>\r\n<!--StartFragment-->";
    let post = "<!--EndFragment-->\r\n</body></html>";
    let start_html = head.len();
    let start_frag = start_html + pre.len();
    let end_frag = start_frag + fragment.len();
    let end_html = end_frag + post.len();
    let head = format!(
        "Version:0.9\r\nStartHTML:{start_html:010}\r\nEndHTML:{end_html:010}\r\nStartFragment:{start_frag:010}\r\nEndFragment:{end_frag:010}\r\n"
    );
    let mut out = head.into_bytes();
    out.extend_from_slice(pre.as_bytes());
    out.extend_from_slice(fragment.as_bytes());
    out.extend_from_slice(post.as_bytes());
    out.push(0);
    out
}

/// 32-bit DIB (BITMAPINFOHEADER + BGRA bottom to top)
fn dib(img: &image::RgbaImage) -> Vec<u8> {
    let (w, h) = (img.width(), img.height());
    let mut out = Vec::with_capacity(40 + (w * h * 4) as usize);
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&(w * h * 4).to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for y in (0..h).rev() {
        for x in 0..w {
            let p = img.get_pixel(x, y).0;
            out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    out
}

/// File list (DROPFILES structure + wide-character paths, double NUL at the end)
fn hdrop(paths: &[String]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&20u32.to_le_bytes()); // pFiles
    out.extend_from_slice(&0i32.to_le_bytes()); // pt.x
    out.extend_from_slice(&0i32.to_le_bytes()); // pt.y
    out.extend_from_slice(&0i32.to_le_bytes()); // fNC
    out.extend_from_slice(&1i32.to_le_bytes()); // fWide
    for p in paths {
        for u in p.encode_utf16() {
            out.extend_from_slice(&u.to_le_bytes());
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

/// Only a file list on the clipboard (pasting in Explorer copies the files)
pub fn set_files(paths: &[String]) -> bool {
    unsafe {
        let mut ok = false;
        for _ in 0..10 {
            if OpenClipboard(std::ptr::null_mut()) != 0 {
                ok = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        if !ok {
            return false;
        }
        EmptyClipboard();
        put(CF_HDROP, &hdrop(paths));
        CloseClipboard();
        true
    }
}

/// Text + HTML + images on the clipboard in one go. The first image as PNG/DIB, all of them as a file list
pub fn set_rich(text: &str, html_fragment: &str, images: &[String]) -> bool {
    unsafe {
        let mut ok = false;
        for _ in 0..10 {
            if OpenClipboard(std::ptr::null_mut()) != 0 {
                ok = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        if !ok {
            return false;
        }
        EmptyClipboard();
        if !text.is_empty() {
            let t: Vec<u8> = wide(&text.replace('\n', "\r\n")).iter().flat_map(|u| u.to_le_bytes()).collect();
            put(CF_UNICODETEXT, &t);
        }
        let html_fmt = RegisterClipboardFormatW(wide("HTML Format").as_ptr());
        if html_fmt != 0 && !html_fragment.is_empty() {
            put(html_fmt, &cf_html(html_fragment));
        }
        if let Some(first) = images.first() {
            if let Ok(im) = image::open(first) {
                let rgba = im.to_rgba8();
                let mut png = Vec::new();
                if rgba.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).is_ok() {
                    let png_fmt = RegisterClipboardFormatW(wide("PNG").as_ptr());
                    if png_fmt != 0 {
                        put(png_fmt, &png);
                    }
                }
                put(CF_DIB, &dib(&rgba));
            }
        }
        // With several images, a file list too (so the receiver can take them all at once)
        if images.len() > 1 {
            put(CF_HDROP, &hdrop(images));
        }
        CloseClipboard();
        true
    }
}
