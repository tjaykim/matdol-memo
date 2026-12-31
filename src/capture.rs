//! Screen capture: the whole screen as an image (RGBA). Windows = GDI (BitBlt), Linux = X11 (GetImage)
//! Returns: (image, screen coordinates of its top left corner (physical pixels))

pub struct Shot {
    pub img: image::RgbaImage,
    /// Screen coordinates of image pixel (0,0) (may be negative with several monitors)
    pub origin: (i32, i32),
}

#[cfg(windows)]
pub fn grab() -> Result<Shot, String> {
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN};
    unsafe {
        let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let w = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let h = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        if w <= 0 || h <= 0 {
            return Err("screen size".into());
        }
        let screen = GetDC(std::ptr::null_mut());
        let mem = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(mem, bmp as _);
        let ok = BitBlt(mem, 0, 0, w, h, screen, x, y, SRCCOPY | CAPTUREBLT) != 0;
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h; // Top to bottom
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB as u32;
        let mut buf = vec![0u8; (w * h * 4) as usize];
        let lines = GetDIBits(mem, bmp, 0, h as u32, buf.as_mut_ptr() as _, &mut info, DIB_RGB_COLORS);
        SelectObject(mem, old);
        DeleteObject(bmp as _);
        DeleteDC(mem);
        ReleaseDC(std::ptr::null_mut(), screen);
        if !ok || lines == 0 {
            return Err("BitBlt".into());
        }
        // BGRA → RGBA
        for px in buf.chunks_exact_mut(4) {
            px.swap(0, 2);
            px[3] = 255;
        }
        let img = image::RgbaImage::from_raw(w as u32, h as u32, buf).ok_or("image")?;
        Ok(Shot { img, origin: (x, y) })
    }
}

#[cfg(target_os = "linux")]
pub fn grab() -> Result<Shot, String> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ConnectionExt, ImageFormat};
    let (conn, screen_num) = x11rb::connect(None).map_err(|e| e.to_string())?;
    let screen = &conn.setup().roots[screen_num];
    let (w, h) = (screen.width_in_pixels, screen.height_in_pixels);
    let reply = conn
        .get_image(ImageFormat::Z_PIXMAP, screen.root, 0, 0, w, h, !0)
        .map_err(|e| e.to_string())?
        .reply()
        .map_err(|e| e.to_string())?;
    if reply.depth < 24 {
        return Err(format!("depth {}", reply.depth));
    }
    let data = reply.data;
    let mut buf = vec![0u8; w as usize * h as usize * 4];
    for (i, px) in buf.chunks_exact_mut(4).enumerate() {
        let s = &data[i * 4..i * 4 + 4];
        px[0] = s[2];
        px[1] = s[1];
        px[2] = s[0];
        px[3] = 255;
    }
    let img = image::RgbaImage::from_raw(w as u32, h as u32, buf).ok_or("image")?;
    Ok(Shot { img, origin: (0, 0) })
}

/// Rectangles of the visible windows (screen coordinates, physical pixels; front to back), without this app's own and very small windows
#[cfg(windows)]
pub fn windows() -> Vec<[i32; 4]> {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible};
    unsafe extern "system" fn each(h: HWND, lp: LPARAM) -> BOOL {
        let out = &mut *(lp as *mut Vec<[i32; 4]>);
        if IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return 1;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, &mut pid);
        if pid == std::process::id() {
            return 1;
        }
        // Skip cloaked windows (hidden app windows on Windows 10/11)
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, &mut cloaked as *mut u32 as _, 4) == 0 && cloaked != 0 {
            return 1;
        }
        // The real window frame without shadow and invisible borders
        let mut r: RECT = std::mem::zeroed();
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS as u32, &mut r as *mut RECT as _, std::mem::size_of::<RECT>() as u32) != 0 && GetWindowRect(h, &mut r) == 0 {
            return 1;
        }
        let (w, hh) = (r.right - r.left, r.bottom - r.top);
        if w >= 40 && hh >= 30 {
            out.push([r.left, r.top, w, hh]);
        }
        1
    }
    let mut v: Vec<[i32; 4]> = Vec::new();
    unsafe {
        EnumWindows(Some(each), &mut v as *mut Vec<[i32; 4]> as LPARAM);
    }
    v
}

#[cfg(target_os = "linux")]
pub fn windows() -> Vec<[i32; 4]> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ConnectionExt, MapState};
    let Ok((conn, screen_num)) = x11rb::connect(None) else { return Vec::new() };
    let root = conn.setup().roots[screen_num].root;
    let Ok(Ok(tree)) = conn.query_tree(root).map(|c| c.reply()) else { return Vec::new() };
    let pid_atom = conn.intern_atom(true, b"_NET_WM_PID").ok().and_then(|c| c.reply().ok()).map(|r| r.atom).unwrap_or(0);
    let me = std::process::id();
    // Whether this window (or one inside the window manager frame) belongs to this app
    let mine = |w: u32| -> bool {
        if pid_atom == 0 {
            return false;
        }
        let pid_of = |w: u32| conn.get_property(false, w, pid_atom, x11rb::protocol::xproto::AtomEnum::CARDINAL, 0, 1).ok().and_then(|c| c.reply().ok()).and_then(|r| r.value32().and_then(|mut i| i.next()));
        if pid_of(w) == Some(me) {
            return true;
        }
        conn.query_tree(w).ok().and_then(|c| c.reply().ok()).map(|t| t.children.iter().any(|&c| pid_of(c) == Some(me))).unwrap_or(false)
    };
    let mut v = Vec::new();
    // query_tree goes bottom → top, so reverse it to start from the front window
    for &w in tree.children.iter().rev() {
        let Ok(Ok(at)) = conn.get_window_attributes(w).map(|c| c.reply()) else { continue };
        if at.map_state != MapState::VIEWABLE || at.override_redirect || mine(w) {
            continue;
        }
        let Ok(Ok(g)) = conn.get_geometry(w).map(|c| c.reply()) else { continue };
        let (ww, hh) = (g.width as i32 + 2 * g.border_width as i32, g.height as i32 + 2 * g.border_width as i32);
        if ww >= 40 && hh >= 30 {
            v.push([g.x as i32, g.y as i32, ww, hh]);
        }
    }
    v
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn windows() -> Vec<[i32; 4]> {
    Vec::new()
}

/// Mouse pointer in screen coordinates (physical pixels). Works outside this app's windows too
#[cfg(windows)]
pub fn cursor_pos() -> Option<(i32, i32)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut p = POINT { x: 0, y: 0 };
    (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x, p.y))
}

#[cfg(target_os = "linux")]
pub fn cursor_pos() -> Option<(i32, i32)> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::ConnectionExt;
    let (conn, n) = x11rb::connect(None).ok()?;
    let root = conn.setup().roots[n].root;
    let r = conn.query_pointer(root).ok()?.reply().ok()?;
    Some((r.root_x as i32, r.root_y as i32))
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn cursor_pos() -> Option<(i32, i32)> {
    None
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn grab() -> Result<Shot, String> {
    Err("unsupported".into())
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn work_area(_x: i32, _y: i32) -> Option<[i32; 4]> {
    None
}

/// Usable window area [x, y, width, height] of the monitor containing screen point (x, y) in physical pixels (without the taskbar)
#[cfg(windows)]
pub fn work_area(x: i32, y: i32) -> Option<[i32; 4]> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST};
    unsafe {
        let m = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut i: MONITORINFO = std::mem::zeroed();
        i.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if m.is_null() || GetMonitorInfoW(m, &mut i) == 0 {
            return None;
        }
        let r = i.rcWork;
        Some([r.left, r.top, r.right - r.left, r.bottom - r.top])
    }
}

#[cfg(target_os = "linux")]
pub fn work_area(x: i32, y: i32) -> Option<[i32; 4]> {
    use x11rb::connection::Connection;
    use x11rb::protocol::randr::ConnectionExt;
    // Wayland does not reveal window positions, so nothing is adjusted
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return None;
    }
    let (conn, n) = x11rb::connect(None).ok()?;
    let root = conn.setup().roots[n].root;
    let all = conn.randr_get_monitors(root, true).ok()?.reply().ok()?.monitors;
    let far = |m: &x11rb::protocol::randr::MonitorInfo| {
        let (l, t) = (m.x as i32, m.y as i32);
        let dx = (l - x).max(x - (l + m.width as i32 - 1)).max(0) as i64;
        let dy = (t - y).max(y - (t + m.height as i32 - 1)).max(0) as i64;
        dx * dx + dy * dy
    };
    all.iter().min_by_key(|m| far(m)).map(|m| [m.x as i32, m.y as i32, m.width as i32, m.height as i32])
}
