use std::error::Error;

use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::i18n::{Text, text};
use crate::win::queue::{Raw, TrayCmd, push};

/// Resource id of the icon build.rs embeds from assets/spaces.ico.
const ICON_RESOURCE: u16 = 1;

pub struct Tray {
    icon: TrayIcon,
    pause: MenuItem,
}

impl Tray {
    /// `spaces` are the configured space names, in order.
    pub fn build(tr: bool, spaces: &[String], paused: bool) -> Result<Tray, Box<dyn Error>> {
        let item = |t: Text| MenuItem::new(text(tr, t), true, None);
        let menu = Menu::new();
        let mut ids = Vec::new();
        for (i, name) in spaces.iter().enumerate() {
            let n = i as u8 + 1;
            let it = MenuItem::new(format!("{n}  {name}"), true, None);
            menu.append(&it)?;
            ids.push((it.id().clone(), TrayCmd::Space(n)));
        }
        menu.append(&PredefinedMenuItem::separator())?;
        let pause = item(if paused { Text::Resume } else { Text::Pause });
        let (config, logs, reload, quit) = (
            item(Text::OpenConfig),
            item(Text::OpenLogs),
            item(Text::Reload),
            item(Text::Quit),
        );
        for (it, cmd) in [
            (&pause, TrayCmd::Pause),
            (&config, TrayCmd::OpenConfig),
            (&logs, TrayCmd::OpenLogs),
            (&reload, TrayCmd::Reload),
        ] {
            menu.append(it)?;
            ids.push((it.id().clone(), cmd));
        }
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&quit)?;
        ids.push((quit.id().clone(), TrayCmd::Quit));

        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
            if let Some((_, cmd)) = ids.iter().find(|(id, _)| *id == e.id) {
                push(Raw::Tray(*cmd));
            }
        })));

        let icon = Icon::from_resource(ICON_RESOURCE, Some((32, 32)))
            .or_else(|_| Icon::from_rgba([0x89, 0xb4, 0xfa, 0xff].repeat(16 * 16), 16, 16))?;
        let icon = TrayIconBuilder::new()
            .with_tooltip(tooltip(tr, paused))
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(true)
            .build()?;
        Ok(Tray { icon, pause })
    }

    pub fn set_paused(&self, tr: bool, paused: bool) {
        self.pause
            .set_text(text(tr, if paused { Text::Resume } else { Text::Pause }));
        let _ = self.icon.set_tooltip(Some(tooltip(tr, paused)));
    }
}

fn tooltip(tr: bool, paused: bool) -> String {
    if paused {
        format!("Spaces — {}", text(tr, Text::Paused))
    } else {
        "Spaces".into()
    }
}
