//! Start automatically at login (no administrator rights needed)
//! Windows: the "matdol memo" value under HKCU\Software\Microsoft\Windows\CurrentVersion\Run
//! Linux: ~/.config/autostart/matdol-memo.desktop (XDG autostart)

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ,
    };

    const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    const NAME: &str = "matdol memo";

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn open(access: u32) -> Option<HKEY> {
        let mut key: HKEY = std::ptr::null_mut();
        let r = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, w(RUN).as_ptr(), 0, access, &mut key) };
        (r == ERROR_SUCCESS).then_some(key)
    }

    pub fn is_enabled() -> bool {
        let Some(key) = open(KEY_QUERY_VALUE) else { return false };
        let r = unsafe { RegQueryValueExW(key, w(NAME).as_ptr(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) };
        unsafe { RegCloseKey(key) };
        r == ERROR_SUCCESS
    }

    pub fn set(on: bool) -> Result<(), String> {
        let key = open(KEY_SET_VALUE).ok_or_else(|| "registry".to_string())?;
        let r = if on {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let cmd = w(&format!("\"{}\"", exe.display()));
            unsafe { RegSetValueExW(key, w(NAME).as_ptr(), 0, REG_SZ, cmd.as_ptr() as *const u8, (cmd.len() * 2) as u32) }
        } else {
            let r = unsafe { RegDeleteValueW(key, w(NAME).as_ptr()) };
            if r == windows_sys::Win32::Foundation::ERROR_FILE_NOT_FOUND { ERROR_SUCCESS } else { r }
        };
        unsafe { RegCloseKey(key) };
        if r == ERROR_SUCCESS { Ok(()) } else { Err(format!("error {r}")) }
    }
}

#[cfg(not(windows))]
mod imp {
    fn file() -> Option<std::path::PathBuf> {
        Some(dirs::config_dir()?.join("autostart").join("matdol-memo.desktop"))
    }

    pub fn is_enabled() -> bool {
        file().map(|f| f.exists()).unwrap_or(false)
    }

    pub fn set(on: bool) -> Result<(), String> {
        let f = file().ok_or("no config dir")?;
        if on {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            std::fs::create_dir_all(f.parent().unwrap()).map_err(|e| e.to_string())?;
            let text = format!(
                "[Desktop Entry]\nType=Application\nName=matdol memo\nExec=\"{}\"\nIcon=matdol-memo\nX-GNOME-Autostart-enabled=true\nNoDisplay=false\n",
                exe.display()
            );
            std::fs::write(&f, text).map_err(|e| e.to_string())
        } else {
            match std::fs::remove_file(&f) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            }
        }
    }
}

pub use imp::{is_enabled, set};
