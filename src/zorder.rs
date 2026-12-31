//! Sets the z-order of board windows directly (Windows).
//! The windowing library requests 'always on top ↔ always at bottom' only once and does not check the result,
//! so when a pinned window is lowered and raised again, this checks the real order and retries until it is right.
//! On Linux the window manager maintains the above/below state, so nothing is needed.

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindow, GetWindowLongW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, SetWindowPos, GWL_EXSTYLE, GW_HWNDNEXT, GW_HWNDPREV,
        HWND_BOTTOM, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, WS_EX_TOPMOST,
    };

    const KEEP: u32 = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER;

    struct Find {
        title: Vec<u16>,
        near: (i32, i32),
        best: Option<(i64, isize)>,
    }

    unsafe extern "system" fn each(h: HWND, lp: LPARAM) -> BOOL {
        let f = &mut *(lp as *mut Find);
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, &mut pid);
        if pid != std::process::id() || IsWindowVisible(h) == 0 {
            return 1;
        }
        let mut buf = [0u16; 512];
        let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32).max(0) as usize;
        let want = &f.title[..f.title.len().min(buf.len() - 1)];
        if &buf[..n] != want {
            return 1;
        }
        let Some(r) = rect(h as isize) else { return 1 };
        // If two boards share a name, take the closer one
        let d = (r[0] - f.near.0).unsigned_abs() as i64 + (r[1] - f.near.1).unsigned_abs() as i64;
        if f.best.map(|(b, _)| d < b).unwrap_or(true) {
            f.best = Some((d, h as isize));
        }
        1
    }

    pub fn find(title: &str, near: (i32, i32)) -> Option<isize> {
        let mut f = Find { title: title.encode_utf16().collect(), near, best: None };
        unsafe { EnumWindows(Some(each), &mut f as *mut Find as LPARAM) };
        f.best.map(|(_, h)| h)
    }

    pub fn rect(h: isize) -> Option<[i32; 4]> {
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        (unsafe { GetWindowRect(h as HWND, &mut r) } != 0).then_some([r.left, r.top, r.right - r.left, r.bottom - r.top])
    }

    /// Whether it is another window the user can see (without the desktop, taskbar and hidden app windows)
    unsafe fn counts(h: HWND) -> bool {
        if IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return false;
        }
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, &mut cloaked as *mut u32 as _, 4) == 0 && cloaked != 0 {
            return false;
        }
        let mut buf = [0u16; 64];
        let n = GetClassNameW(h, buf.as_mut_ptr(), buf.len() as i32).max(0) as usize;
        let class = String::from_utf16_lossy(&buf[..n]);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            return false;
        }
        rect(h as isize).map(|r| r[2] > 1 && r[3] > 1).unwrap_or(false)
    }

    unsafe fn topmost(h: HWND) -> bool {
        GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0
    }

    /// Behind all other windows. Does nothing if already at the back
    pub fn to_bottom(h: isize) {
        let h = h as HWND;
        unsafe {
            if IsWindow(h) == 0 {
                return;
            }
            let mut done = !topmost(h);
            let mut w = GetWindow(h, GW_HWNDNEXT);
            // Windows may change while walking the order, so limit the number of steps
            for _ in 0..2000 {
                if !done || w.is_null() {
                    break;
                }
                done = !counts(w);
                w = GetWindow(w, GW_HWNDNEXT);
            }
            if !done {
                // First leave the 'topmost' group, then go to the back
                SetWindowPos(h, HWND_NOTOPMOST, 0, 0, 0, 0, KEEP);
                SetWindowPos(h, HWND_BOTTOM, 0, 0, 0, 0, KEEP);
            }
        }
    }

    /// Into the 'topmost' group. Does nothing if no normal window is above
    pub fn to_top(h: isize) {
        let h = h as HWND;
        unsafe {
            if IsWindow(h) == 0 {
                return;
            }
            let mut done = topmost(h);
            let mut w = GetWindow(h, GW_HWNDPREV);
            for _ in 0..2000 {
                if !done || w.is_null() {
                    break;
                }
                done = topmost(w) || !counts(w);
                w = GetWindow(w, GW_HWNDPREV);
            }
            if !done {
                // Sometimes only the topmost flag remains while the order is unchanged, so remove it once and set it again
                SetWindowPos(h, HWND_NOTOPMOST, 0, 0, 0, 0, KEEP);
                SetWindowPos(h, HWND_TOPMOST, 0, 0, 0, 0, KEEP);
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn find(_title: &str, _near: (i32, i32)) -> Option<isize> {
        None
    }
    pub fn rect(_h: isize) -> Option<[i32; 4]> {
        None
    }
    pub fn to_bottom(_h: isize) {}
    pub fn to_top(_h: isize) {}
}

pub use imp::{find, rect, to_bottom, to_top};
