// Windows executable icon (only when windres is available; otherwise build without an icon)
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let ico = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets").join("icon.ico");
    let rc = out.join("icon.rc");
    let _ = std::fs::write(&rc, format!("1 ICON \"{}\"\n", ico.display().to_string().replace('\\', "/")));
    let obj = out.join("icon_res.o");
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let ok = if env == "gnu" {
        ["x86_64-w64-mingw32-windres", "windres"].iter().any(|w| {
            std::process::Command::new(w).arg(&rc).arg("-O").arg("coff").arg("-o").arg(&obj).status().map(|s| s.success()).unwrap_or(false)
        })
    } else {
        false
    };
    if ok {
        println!("cargo:rustc-link-arg-bins={}", obj.display());
    }
}
