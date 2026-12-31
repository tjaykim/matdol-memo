#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod listedit;
mod model;
mod richtext;
mod tray;
mod winclip;
mod i18n;
mod capture;
mod i18n_en;
mod help;
mod fonts;
mod chrome;
mod autostart;
mod i18n_ja;
mod i18n_zh;
mod i18n_es;
mod i18n_tw;
mod help_tw;
mod i18n_fr;
mod help_fr;
mod i18n_de;
mod help_de;
mod i18n_it;
mod help_it;
mod i18n_pt;
mod help_pt;
mod i18n_ru;
mod help_ru;
mod i18n_tr;
mod help_tr;
mod i18n_vi;
mod help_vi;
mod i18n_th;
mod help_th;
mod i18n_id;
mod help_id;
mod i18n_hi;
mod help_hi;
mod i18n_ar;
mod help_ar;
mod imelang;
mod videorec;
mod zorder;
mod capbox;
mod explorer;
mod single;

use eframe::egui;

fn main() -> eframe::Result {
    install_crash_report();
    // Already running: call those windows to the front and exit
    let Some(guard) = single::acquire() else { return Ok(()) };
    // Language chosen during setup (the installer leaves install_lang.txt next to the executable; read once, then deleted).
    // Set early so that on first run the sample notes are created in that language
    let inst_lang = installer_lang();
    if let Some(l) = &inst_lang {
        i18n::set_lang(l);
    }
    let mut db = load_or_ask(inst_lang.is_some());
    if let Some(l) = inst_lang {
        db.settings.lang = l;
        let _ = db.save();
    }
    i18n::set_lang(&db.settings.lang);
    let lang = db.settings.lang.clone();
    if let Some(n) = db.load_notice.take() {
        rfd::MessageDialog::new().set_title("matdol memo").set_level(rfd::MessageLevel::Warning).set_description(n).show();
    }

    // Root window: an invisible 1x1 transparent window. Board windows are created from it
    let viewport = egui::ViewportBuilder::default()
        .with_title("matdol memo")
        .with_inner_size([1.0, 1.0])
        .with_position([0.0, 0.0])
        .with_decorations(false)
        .with_transparent(true)
        .with_taskbar(false)
        .with_resizable(false)
        .with_mouse_passthrough(true)
        .with_icon(tray::app_icon_data());
    let options = eframe::NativeOptions {
        viewport,
        persist_window: false,
        // With several windows, waiting for vsync in each makes motion choppy → off; repaint only when needed
        glow_options: {
            let mut g = eframe::egui_glow::GlowConfiguration::default();
            g.vsync = false;
            g
        },
        ..Default::default()
    };

    eframe::run_native(
        "matdol-memo",
        options,
        Box::new(move |cc| {
            setup_fonts(&cc.egui_ctx);
            fonts::ensure_lang(&cc.egui_ctx, &lang);
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            let tray = tray::Tray::start(cc.egui_ctx.clone());
            guard.listen(cc.egui_ctx.clone(), tray.tx.clone());
            Ok(Box::new(app::MemoApp::new(db, tray, &cc.egui_ctx)))
        }),
    )
}

/// Load the notes. If the file exists but cannot be read, ask instead of starting fresh (so empty notes never overwrite real ones)
fn load_or_ask(lang_known: bool) -> model::Db {
    use rfd::{MessageButtons, MessageDialog, MessageDialogResult};
    loop {
        let e = match model::Db::load() {
            Ok(db) => return db,
            Err(e) => e,
        };
        let custom = model::data_dir() != model::home_dir();
        let say = || {
            let mut t = i18n::trf("메모 파일을 읽을 수 없습니다.\n{}", &[&e]) + "\n\n";
            t.push_str(&if custom {
                i18n::trf("예: 다시 시도\n아니요: 기본 저장 폴더({})로 시작\n취소: 끝내기", &[&model::home_dir().display()])
            } else {
                i18n::tr("확인: 다시 시도\n취소: 끝내기").to_string()
            });
            t
        };
        // The notes are not loaded yet, so the chosen language is unknown → show English, then Korean (the first language of the app)
        let mut text = say();
        if !lang_known {
            i18n::set_lang("ko");
            text = format!("{text}\n\n{}", say());
            i18n::set_lang("en");
        }
        let r = MessageDialog::new()
            .set_title("matdol memo")
            .set_level(rfd::MessageLevel::Error)
            .set_description(text)
            .set_buttons(if custom { MessageButtons::YesNoCancel } else { MessageButtons::OkCancel })
            .show();
        match r {
            MessageDialogResult::Ok | MessageDialogResult::Yes => {}
            MessageDialogResult::No if custom => {
                if model::set_data_dir(&model::home_dir()).is_err() {
                    std::process::exit(1);
                }
            }
            _ => std::process::exit(0),
        }
    }
}

/// Language left by the installer (ko/en/ja/zh/es ...). The file is deleted after reading
fn installer_lang() -> Option<String> {
    let f = std::env::current_exe().ok()?.parent()?.join("install_lang.txt");
    let l = std::fs::read_to_string(&f).ok()?.trim().to_string();
    let _ = std::fs::remove_file(&f);
    i18n::LANGS.iter().any(|(c, _)| *c == l).then_some(l)
}

/// If the program crashes, write the reason to crash.log in the data folder and, on Windows, show a message box
/// (the Windows build has no console, so it would otherwise vanish silently)
fn install_crash_report() {
    std::panic::set_hook(Box::new(|info| {
        let msg = format!(
            "{}\n{}\n{}",
            i18n::trf("matdol memo {} 오류", &[&env!("CARGO_PKG_VERSION")]),
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
            info
        );
        eprintln!("{msg}");
        let dir = model::home_dir();
        let _ = std::fs::create_dir_all(&dir);
        let log = dir.join("crash.log");
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log) {
            use std::io::Write;
            let _ = writeln!(f, "{msg}\n");
        }
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
            let text = format!("{msg}\n\n{}", i18n::trf("기록: {}", &[&log.display()]));
            let w = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
            let (t, c) = (w(&text), w("matdol memo"));
            unsafe {
                MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), MB_OK | MB_ICONERROR);
            }
        }
    }));
}

/// Korean fonts: use those installed on the system (not embedded, to keep the executable small)
fn setup_fonts(ctx: &egui::Context) {
    let mut candidates: Vec<std::path::PathBuf> = vec![];
    #[cfg(windows)]
    {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        for f in ["malgun.ttf", "gulim.ttc", "batang.ttc"] {
            candidates.push(std::path::Path::new(&windir).join("Fonts").join(f));
        }
    }
    #[cfg(not(windows))]
    {
        for f in [
            "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/unfonts-core/UnDotum.ttf",
            "/System/Library/Fonts/AppleSDGothicNeo.ttc", // macOS
        ] {
            candidates.push(f.into());
        }
        // Other locations: search by name
        for dir in ["/usr/share/fonts", "/usr/local/share/fonts"] {
            find_fonts(std::path::Path::new(dir), &mut candidates, 0);
        }
        if let Some(home) = dirs::home_dir() {
            find_fonts(&home.join(".local/share/fonts"), &mut candidates, 0);
            find_fonts(&home.join(".fonts"), &mut candidates, 0);
        }
    }

    let mut fonts = egui::FontDefinitions::default();
    let mut korean: Option<std::path::PathBuf> = None;
    for path in candidates {
        if let Some(fd) = fonts::font_data(&path, 0) {
            fonts.font_data.insert("korean".into(), std::sync::Arc::new(fd));
            for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts.families.entry(fam).or_default().push("korean".into());
            }
            korean = Some(path);
            break;
        }
    }
    // Bold font (for titles): the bold face of the same font, or the regular one
    let mut bold_list: Vec<String> = vec![];
    let mut bold_paths: Vec<std::path::PathBuf> = vec![];
    #[cfg(windows)]
    {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        bold_paths.push(std::path::Path::new(&windir).join("Fonts").join("malgunbd.ttf"));
    }
    if let Some(k) = &korean {
        let s = k.to_string_lossy();
        for (a, b) in [("Regular", "Bold"), ("NanumGothic.ttf", "NanumGothicBold.ttf"), ("UnDotum.ttf", "UnDotumBold.ttf")] {
            if s.contains(a) {
                bold_paths.push(s.replace(a, b).into());
            }
        }
    }
    for bp in bold_paths {
        if let Some(fd) = fonts::font_data(&bp, 0) {
            fonts.font_data.insert("korean_bold".into(), std::sync::Arc::new(fd));
            bold_list.push("korean_bold".into());
            break;
        }
    }
    let prop = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    bold_list.extend(prop);
    fonts.families.insert(egui::FontFamily::Name("bold".into()), bold_list);
    fonts::register_families(&mut fonts);
    ctx.set_fonts(fonts);
}

#[cfg(not(windows))]
fn find_fonts(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>, depth: u32) {
    if depth > 4 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            find_fonts(&p, out, depth + 1);
        } else {
            let n = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
            let korean = n.contains("nanum") || n.contains("cjk") || n.contains("kr") || n.contains("malgun") || n.contains("baekmuk") || n.contains("undotum");
            let ok_ext = n.ends_with(".ttf") || n.ends_with(".otf") || n.ends_with(".ttc");
            if korean && ok_ext && !n.contains("bold") && !n.contains("mono") {
                out.push(p);
            }
        }
    }
}
