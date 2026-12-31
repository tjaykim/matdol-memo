//! Single instance: two running copies (start at login + clicking the icon) would overwrite each other's data file,
//! so the later one tells the first to come to the front and exits.
use crate::tray::TrayCmd;
use eframe::egui;
use std::sync::mpsc::Sender;

fn key() -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    crate::model::home_dir().hash(&mut h);
    format!("matdol-memo-{:016x}", h.finish())
}

/// Token held by the first instance
#[cfg(windows)]
pub struct Guard(isize);
#[cfg(target_os = "linux")]
pub struct Guard(Option<std::os::unix::net::UnixListener>);
#[cfg(not(any(windows, target_os = "linux")))]
pub struct Guard;

/// None after notifying the running instance. (If the token cannot be created, do not block; just run)
#[cfg(windows)]
pub fn acquire() -> Option<Guard> {
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent};
    use windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;
    let name: Vec<u16> = format!("Local\\{}", key()).encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let h = CreateEventW(std::ptr::null(), 0, 0, name.as_ptr());
        if !h.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            AllowSetForegroundWindow(u32::MAX); // ASFW_ANY: lets the first instance bring its windows to the front
            SetEvent(h);
            return None;
        }
        Some(Guard(h as isize))
    }
}

#[cfg(target_os = "linux")]
pub fn acquire() -> Option<Guard> {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
    let Ok(addr) = SocketAddr::from_abstract_name(key()) else { return Some(Guard(None)) };
    match UnixListener::bind_addr(&addr) {
        Ok(l) => Some(Guard(Some(l))),
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse && UnixStream::connect_addr(&addr).is_ok() => None,
        Err(_) => Some(Guard(None)),
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn acquire() -> Option<Guard> {
    Some(Guard)
}

impl Guard {
    /// Wait for the signal that another copy was started, then bring the note windows to the front (same as clicking the tray icon)
    pub fn listen(self, ctx: egui::Context, tx: Sender<TrayCmd>) {
        #[cfg(any(windows, target_os = "linux"))]
        std::thread::spawn(move || {
            while self.wait() {
                if tx.send(TrayCmd::Raise).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        #[cfg(not(any(windows, target_os = "linux")))]
        let _ = (ctx, tx);
    }

    #[cfg(windows)]
    fn wait(&self) -> bool {
        use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
        use windows_sys::Win32::System::Threading::{WaitForSingleObject, INFINITE};
        self.0 != 0 && unsafe { WaitForSingleObject(self.0 as _, INFINITE) } == WAIT_OBJECT_0
    }

    #[cfg(target_os = "linux")]
    fn wait(&self) -> bool {
        self.0.as_ref().map(|l| l.accept().is_ok()).unwrap_or(false)
    }
}
