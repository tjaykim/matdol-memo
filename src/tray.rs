//! Tray (notification area) icon
use eframe::egui;
use std::sync::mpsc::{channel, Receiver, Sender};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

pub enum TrayCmd {
    Toggle,
    Raise,
    PinTop,
    Show,
    NewProject,
    Help,
    Quit,
    /// Gather all boards back onto the screen
    Gather,
}

pub struct Tray {
    pub rx: Receiver<TrayCmd>,
    pub tx: Sender<TrayCmd>,
    /// Whether the tray icon was really created (if not, closing the window quits)
    pub ok: bool,
    #[cfg(not(target_os = "linux"))]
    _icon: Option<tray_icon::TrayIcon>,
}

const W: u32 = 32;

/// Icon: a sheet of lined note paper at an angle (assets/icon256.png scaled to size)
static ICON_PNG: &[u8] = include_bytes!("../assets/icon256.png");

fn icon_rgba_n(n: u32) -> Vec<u8> {
    match image::load_from_memory(ICON_PNG) {
        Ok(im) => im.resize_exact(n, n, image::imageops::FilterType::Lanczos3).to_rgba8().into_raw(),
        Err(_) => vec![255u8; (n * n * 4) as usize],
    }
}

fn icon_rgba() -> Vec<u8> {
    icon_rgba_n(W)
}

pub fn app_icon_data() -> egui::IconData {
    egui::IconData { rgba: icon_rgba_n(64), width: 64, height: 64 }
}

fn labels() -> [&'static str; 7] {
    use crate::i18n::tr;
    [tr("메모 창 맨 위로 보이기"), tr("새 메모판 만들기"), tr("관리 창 열기"), tr("메모 창 숨기기/보이기"), tr("종료"), tr("설명 / 정보"), tr("메모판 모두 화면 안으로 모으기")]
}

fn build_menu() -> (Menu, Vec<MenuItem>) {
    let menu = Menu::new();
    let items: Vec<MenuItem> = labels().iter().map(|l| MenuItem::new(*l, true, None)).collect();
    let _ = menu.append_items(&[&items[0], &items[1], &PredefinedMenuItem::separator(), &items[2], &items[3], &items[6], &items[5], &PredefinedMenuItem::separator(), &items[4]]);
    (menu, items)
}

impl Tray {
    pub fn start(ctx: egui::Context) -> Tray {
        let (tx, rx) = channel();

        // Click/menu events → forwarded to the app, waking the UI (works while windows are hidden)
        let (menu, items) = build_menu();
        let ids: Vec<tray_icon::menu::MenuId> = items.iter().map(|i| i.id().clone()).collect();
        let ids2 = ids.clone();
        {
            let tx = tx.clone();
            let ctx = ctx.clone();
            MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
                let cmd = match ids.iter().position(|i| *i == e.id) {
                    Some(0) => TrayCmd::Raise,
                    Some(1) => TrayCmd::NewProject,
                    Some(2) => TrayCmd::Show,
                    Some(3) => TrayCmd::Toggle,
                    Some(4) => TrayCmd::Quit,
                    Some(5) => TrayCmd::Help,
                    Some(6) => TrayCmd::Gather,
                    _ => return,
                };
                let _ = tx.send(cmd);
                ctx.request_repaint();
            })));
        }
        {
            let tx = tx.clone();
            let ctx = ctx.clone();
            TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
                // Single click = bring the note windows to the front (back to normal once another program is used), double click = same, activated
                match e {
                    TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => {
                        let _ = tx.send(TrayCmd::PinTop);
                        ctx.request_repaint();
                    }
                    TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } => {
                        let _ = tx.send(TrayCmd::Raise);
                        ctx.request_repaint();
                    }
                    _ => {}
                }
            }));
        }

        let icon = tray_icon::Icon::from_rgba(icon_rgba(), W, W).expect("icon");

        // Linux: needs a GTK event loop, so it runs on its own thread
        #[cfg(target_os = "linux")]
        {
            let _ = menu; // The menu is created inside the thread (GTK objects cannot cross threads)
            let (ok_tx, ok_rx) = channel();
            std::thread::spawn(move || {
                // The indicator library is loaded at run time and its crate panics when it is missing.
                // Without it the app still works, just without a tray icon.
                let has_indicator = ["libayatana-appindicator3.so.1", "libappindicator3.so.1"].into_iter().any(|n| unsafe { libloading::Library::new(n) }.map(std::mem::forget).is_ok());
                if !has_indicator || gtk::init().is_err() {
                    let _ = ok_tx.send(false);
                    return;
                }
                let menu = Menu::new();
                let it: Vec<MenuItem> = ids2.iter().zip(labels()).map(|(id, l)| MenuItem::with_id(id.clone(), l, true, None)).collect();
                let _ = menu.append_items(&[&it[0], &it[1], &PredefinedMenuItem::separator(), &it[2], &it[3], &it[6], &it[5], &PredefinedMenuItem::separator(), &it[4]]);
                let tray = TrayIconBuilder::new()
                    .with_menu(Box::new(menu))
                    .with_tooltip("matdol memo")
                    .with_icon(icon)
                    .build();
                let ok = tray.is_ok();
                let _ = ok_tx.send(ok);
                if ok {
                    let _keep = tray;
                    gtk::main();
                }
            });
            let ok = ok_rx.recv_timeout(std::time::Duration::from_secs(3)).unwrap_or(false);
            Tray { rx, tx, ok }
        }

        #[cfg(not(target_os = "linux"))]
        {
            let _ = (items, ids2);
            let tray = TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip("matdol memo")
                .with_icon(icon)
                .with_menu_on_left_click(false)
                .build()
                .ok();
            Tray { rx, tx, ok: tray.is_some(), _icon: tray }
        }
    }
}
