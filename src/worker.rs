//! One background thread for the slow effects, so the message loop never waits on them.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};

use crate::switch::Effect;
use crate::win::queue::{Raw, push};
use crate::win::shell;

/// Applies one effect. The OSD belongs to the message loop and is skipped here.
pub fn apply(effect: &Effect, original: &Path) -> Result<(), String> {
    let r = match effect {
        Effect::Wallpaper(p) => shell::set_wallpaper(p),
        Effect::SetFolder(p) => shell::set_desktop_path(p),
        Effect::RestoreFolder => shell::set_desktop_path(original),
        Effect::DeskletLayout(name) => match std::env::var_os("APPDATA") {
            Some(appdata) => crate::desklet::request_layout(Path::new(&appdata), name),
            None => Ok(()),
        },
        Effect::Launch(app) => shell::launch(app),
        Effect::Osd { .. } => Ok(()),
    };
    r.map_err(|e| e.to_string())
}

pub struct Worker {
    tx: Sender<Vec<Effect>>,
}

impl Worker {
    /// `original` is the user's own Desktop path, for `RestoreFolder`.
    pub fn spawn(original: PathBuf) -> Worker {
        let (tx, rx) = channel::<Vec<Effect>>();
        std::thread::spawn(move || {
            // The wallpaper call is COM.
            unsafe {
                let _ = windows::Win32::System::Com::CoInitializeEx(
                    None,
                    windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
                );
            }
            // shortcut: a burst of fast switches is applied in full, one after another;
            // collapse stale folder/wallpaper effects if switching ever feels slow.
            for effects in rx {
                for e in &effects {
                    if let Err(msg) = apply(e, &original) {
                        push(Raw::WorkerDone(Err(msg)));
                    }
                }
            }
        });
        Worker { tx }
    }

    pub fn run(&self, effects: Vec<Effect>) {
        let _ = self.tx.send(effects);
    }
}
