//! Show a file's folder in the file manager. A window already showing the folder is brought to the front instead of opening a new one.

use std::path::{Path, PathBuf};

/// The folder to show and the file to select (if it still exists). None if the folder is gone too
fn target(path: &Path) -> Option<(PathBuf, Option<PathBuf>)> {
    if path.is_dir() {
        return Some((path.to_path_buf(), None));
    }
    let dir = path.parent().filter(|d| d.is_dir())?;
    Some((dir.to_path_buf(), path.exists().then(|| path.to_path_buf())))
}

/// path = a file (shown selected) or a folder. false if there is no folder.
/// Opened on a separate thread so the UI does not freeze if the file manager answers late
pub fn show(path: &str) -> bool {
    let Some((dir, file)) = target(Path::new(path)) else { return false };
    std::thread::spawn(move || sys::show(&dir, file.as_deref()));
    true
}

#[cfg(windows)]
mod sys {
    use std::path::{Path, PathBuf};
    use windows::core::{Interface, HSTRING};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IServiceProvider, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Shell::Common::ITEMIDLIST;
    use windows::Win32::UI::Shell::*;
    use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible, SetForegroundWindow, ShowWindow, SW_RESTORE};

    pub fn show(dir: &Path, file: Option<&Path>) {
        unsafe {
            let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            if !raise(dir, file) {
                open(dir, file);
            }
            if com {
                CoUninitialize();
            }
        }
    }

    /// Find an open Explorer window showing this folder and bring it to the front
    unsafe fn raise(dir: &Path, file: Option<&Path>) -> bool {
        let Ok(wins) = CoCreateInstance::<_, IShellWindows>(&ShellWindows, None, CLSCTX_ALL) else { return false };
        for i in 0..wins.Count().unwrap_or(0) {
            let Ok(disp) = wins.Item(&VARIANT::from(i)) else { continue };
            if let Some((hwnd, view)) = folder_window(&disp, dir) {
                if IsIconic(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                }
                let _ = SetForegroundWindow(hwnd);
                if let Some(f) = file {
                    select(&view, f);
                }
                return true;
            }
        }
        false
    }

    /// If a window shows dir, that window and its list view
    unsafe fn folder_window(disp: &windows::Win32::System::Com::IDispatch, dir: &Path) -> Option<(HWND, IShellView)> {
        let app: IWebBrowserApp = disp.cast().ok()?;
        let hwnd = HWND(app.HWND().ok()?.0 as *mut _);
        let sp: IServiceProvider = disp.cast().ok()?;
        let br: IShellBrowser = sp.QueryService(&SID_STopLevelBrowser).ok()?;
        let view = br.QueryActiveShellView().ok()?;
        // A background tab in Windows 11 stays hidden even when the window is raised, so skip it and leave it to Explorer
        let shown = view.GetWindow().map(|w| IsWindowVisible(w).as_bool()).unwrap_or(false);
        if !shown && !IsIconic(hwnd).as_bool() {
            return None;
        }
        let fv: IFolderView = view.cast().ok()?;
        let pf: IPersistFolder2 = fv.GetFolder().ok()?;
        let pidl = pf.GetCurFolder().ok()?;
        let mut buf = [0u16; 1024];
        let ok = SHGetPathFromIDListEx(pidl, &mut buf, GPFIDL_DEFAULT).as_bool();
        CoTaskMemFree(Some(pidl as *const _));
        let n = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        (ok && same(Path::new(&String::from_utf16_lossy(&buf[..n])), dir)).then_some((hwnd, view))
    }

    fn same(a: &Path, b: &Path) -> bool {
        let full = |p: &Path| -> PathBuf { std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()) };
        full(a).to_string_lossy().to_lowercase() == full(b).to_string_lossy().to_lowercase()
    }

    unsafe fn pidl(p: &Path) -> Option<*mut ITEMIDLIST> {
        let mut out = std::ptr::null_mut();
        SHParseDisplayName(&HSTRING::from(p.as_os_str()), None, &mut out, 0, None).ok()?;
        (!out.is_null()).then_some(out)
    }

    unsafe fn select(view: &IShellView, file: &Path) {
        if let Some(id) = pidl(file) {
            let flags = SVSI_SELECT.0 | SVSI_DESELECTOTHERS.0 | SVSI_ENSUREVISIBLE.0 | SVSI_FOCUSED.0;
            let _ = view.SelectItem(ILFindLastID(id), flags as u32);
            CoTaskMemFree(Some(id as *const _));
        }
    }

    unsafe fn open(dir: &Path, file: Option<&Path>) {
        if let Some(id) = file.and_then(|f| pidl(f)) {
            let r = SHOpenFolderAndSelectItems(id, None, 0);
            CoTaskMemFree(Some(id as *const _));
            if r.is_ok() {
                return;
            }
        }
        let _ = std::process::Command::new("explorer").arg(dir).spawn();
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod sys {
    use std::path::Path;

    /// macOS: Finder reuses a window that already shows the folder
    pub fn show(dir: &Path, file: Option<&Path>) {
        let mut c = std::process::Command::new("open");
        match file {
            Some(f) => c.arg("-R").arg(f),
            None => c.arg(dir),
        };
        let _ = c.spawn().map(|mut c| c.wait());
    }
}

#[cfg(target_os = "linux")]
mod sys {
    use std::path::Path;
    use std::process::{Command, Stdio};
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::*;

    const MANAGERS: [&str; 9] = ["nautilus", "nemo", "thunar", "dolphin", "caja", "pcmanfm", "pcmanfm-qt", "io.elementary.files", "spacefm"];

    pub fn show(dir: &Path, file: Option<&Path>) {
        if raise(dir).unwrap_or(false) {
            return;
        }
        // Open with the file selected (the common method most file managers support); if that fails, only the folder
        if let Some(f) = file {
            let ok = Command::new("dbus-send")
                .args(["--session", "--print-reply", "--reply-timeout=4000", "--dest=org.freedesktop.FileManager1", "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1.ShowItems"])
                .arg(format!("array:string:{}", uri(f)))
                .arg("string:")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ok {
                return;
            }
        }
        let _ = Command::new("xdg-open").arg(dir).spawn().map(|mut c| c.wait());
    }

    pub fn uri(p: &Path) -> String {
        use std::os::unix::ffi::OsStrExt;
        let mut s = String::from("file://");
        for &b in p.as_os_str().as_bytes() {
            if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
                s.push(b as char);
            } else {
                s.push_str(&format!("%{b:02X}"));
            }
        }
        s
    }

    /// Whether a window title is this folder: folder name or full path, possibly followed by " - program name"
    pub fn title_is(title: &str, dir: &Path) -> bool {
        let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        [name, dir.to_string_lossy().to_string()].iter().any(|n| {
            !n.is_empty() && title.strip_prefix(n.as_str()).map(|r| r.is_empty() || [" - ", " — ", " – "].iter().any(|d| r.starts_with(d))).unwrap_or(false)
        })
    }

    /// X11: bring the file manager window showing this folder to the front (Wayland cannot control other apps' windows)
    fn raise(dir: &Path) -> Result<bool, Box<dyn std::error::Error>> {
        let (c, n) = x11rb::connect(None)?;
        let root = c.setup().roots[n].root;
        let atom = |s: &str| -> Result<u32, Box<dyn std::error::Error>> { Ok(c.intern_atom(false, s.as_bytes())?.reply()?.atom) };
        let (list, name, active) = (atom("_NET_CLIENT_LIST_STACKING")?, atom("_NET_WM_NAME")?, atom("_NET_ACTIVE_WINDOW")?);
        let wins: Vec<u32> = c.get_property(false, root, list, AtomEnum::WINDOW, 0, 4096)?.reply()?.value32().map(|v| v.collect()).unwrap_or_default();
        for w in wins.into_iter().rev() {
            let class = c.get_property(false, w, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)?.reply()?.value;
            let class = String::from_utf8_lossy(&class).to_lowercase();
            if !class.split('\0').any(|x| MANAGERS.contains(&x) || x.starts_with("org.gnome.nautilus") || x == "org.kde.dolphin") {
                continue;
            }
            let title = c.get_property(false, w, name, AtomEnum::ANY, 0, 1024)?.reply()?.value;
            if title_is(&String::from_utf8_lossy(&title), dir) {
                let ev = ClientMessageEvent::new(32, w, active, [2, x11rb::CURRENT_TIME, 0, 0, 0]);
                c.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, ev)?;
                // Close the connection only after the server has received everything (closing early may drop the request)
                c.get_input_focus()?.reply()?;
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn titles_and_targets() {
        let d = Path::new("/home/a/attachments/capture");
        for t in ["capture", "capture - Thunar", "/home/a/attachments/capture - 파일 관리자", "capture — Dolphin"] {
            assert!(sys::title_is(t, d), "{t}");
        }
        for t in ["captures", "capture2 - Thunar", "my capture", ""] {
            assert!(!sys::title_is(t, d), "{t}");
        }
        assert_eq!(sys::uri(Path::new("/a b/캡,1.png")), "file:///a%20b/%EC%BA%A1%2C1.png");
        let tmp = std::env::temp_dir();
        // Deleted file: only the folder; no folder: nothing to open
        assert_eq!(target(&tmp.join("no-such-file.png")), Some((tmp.clone(), None)));
        assert_eq!(target(Path::new("/no-such-dir/x.png")), None);
    }
}
