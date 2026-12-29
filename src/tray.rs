use rune::{Tray, TrayEvent, TrayIcon, TrayItem, TraySpec, WindowHandle};
use std::sync::atomic::{AtomicBool, Ordering};

static INSTALLED: AtomicBool = AtomicBool::new(false);

pub fn closed(_: &mut crate::State, tx: &mut rune::Tx) {
    if !INSTALLED.load(Ordering::Relaxed) {
        tx.quit();
    }
}

fn icon() -> TrayIcon {
    let mut pixels = Vec::with_capacity(4096);
    for y in 0..32 {
        for x in 0..32 {
            let front = (12..31).contains(&x) && (12..29).contains(&y);
            let back = (1..24).contains(&x) && (3..22).contains(&y);
            let pixel = if front {
                if (15..28).contains(&x) && (15..26).contains(&y) {
                    if y == 23 && (20..24).contains(&x) {
                        [255, 255, 255, 255]
                    } else {
                        [16, 48, 54, 255]
                    }
                } else {
                    [121, 236, 210, 255]
                }
            } else if back && !(x >= 10 && y >= 10) {
                if (4..21).contains(&x) && (6..19).contains(&y) {
                    [23, 68, 72, 255]
                } else {
                    [225, 255, 248, 255]
                }
            } else {
                [0, 0, 0, 0]
            };
            pixels.extend(pixel);
        }
    }
    TrayIcon::rgba(32, 32, pixels)
}

pub fn installer(app: rune::AppHandle<crate::State>) -> impl FnMut(&WindowHandle) {
    let mut tray = None;
    move |window| {
        if tray.is_some() {
            return;
        }
        let spec = TraySpec {
            menu_on_primary_click: false,
            tooltip: "Sync Desk".into(),
            id: "sync-desk".into(),
            icon_name: Default::default(),
            accept_file_drops: false,
            title: "Sync Desk".into(),
            icon: icon(),
            menu: vec![
                TrayItem::action("show", "Abrir Sync Desk"),
                TrayItem::action("quit", "Salir"),
            ],
        };
        let handle = window.clone();
        let app = app.clone();
        let result = Tray::new(spec, move |event: TrayEvent| match event {
            TrayEvent::Activate { .. } => {
                handle.open();
            }
            TrayEvent::Menu(id) if id == "quit" => {
                app.update(|_, tx| tx.quit());
            }
            TrayEvent::Menu(id) if id == "show" => {
                handle.open();
            }
            _ => {}
        });
        match result {
            Ok(item) => {
                tray = Some(item);
                INSTALLED.store(true, Ordering::Relaxed);
            }
            Err(e) => eprintln!("No se pudo crear el icono de bandeja. {e}"),
        }
    }
}
