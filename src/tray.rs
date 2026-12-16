//! Icona nell'area di notifica (tray) con menu "Apri" / "Esci".

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};

/// Richieste arrivate dalla tray, lette dal programma principale.
#[derive(Default)]
pub struct TrayRequests {
    pub show: AtomicBool,
    pub quit: AtomicBool,
}

const ID_OPEN: &str = "open";
const ID_QUIT: &str = "quit";

pub fn create(ctx: egui::Context, req: Arc<TrayRequests>) -> Result<TrayIcon, String> {
    let menu = Menu::new();
    let open = MenuItem::with_id(ID_OPEN, "Apri", true, None);
    let quit = MenuItem::with_id(ID_QUIT, "Chiudi programma", true, None);
    menu.append_items(&[&open, &PredefinedMenuItem::separator(), &quit])
        .map_err(|e| e.to_string())?;

    let icon = Icon::from_rgba(crate::icon::tray_rgba(32), 32, 32).map_err(|e| e.to_string())?;

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false) // il menu compare con il tasto destro
        .with_tooltip("Gamepad Mapper")
        .with_icon(icon)
        .build()
        .map_err(|e| e.to_string())?;

    // Doppio click sull'icona: riapre la finestra.
    {
        let ctx = ctx.clone();
        let req = req.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = event
            {
                req.show.store(true, Ordering::SeqCst);
                ctx.request_repaint();
            }
        }));
    }

    // Voci del menu (tasto destro).
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        if event.id == ID_OPEN {
            req.show.store(true, Ordering::SeqCst);
        } else if event.id == ID_QUIT {
            req.quit.store(true, Ordering::SeqCst);
        }
        ctx.request_repaint();
    })));

    Ok(tray)
}
