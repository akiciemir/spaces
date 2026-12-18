//! Thin layer over `winvd`. Indexes are 0-based.

use std::ffi::c_void;

use winvd::{DesktopEvent, DesktopEventThread, Result};

use super::queue::{Raw, push};
use crate::switch::Setup;

fn hwnd(h: isize) -> windows::Win32::Foundation::HWND {
    windows::Win32::Foundation::HWND(h as *mut c_void)
}

pub fn count() -> Result<u32> {
    winvd::get_desktop_count()
}

pub fn current() -> Result<u32> {
    winvd::get_current_desktop()?.get_index()
}

pub fn switch(i: u32) -> Result<()> {
    winvd::switch_desktop(i)
}

pub fn move_window(h: isize, i: u32) -> Result<()> {
    winvd::move_window_to_desktop(i, &hwnd(h))
}

pub fn names() -> Result<Vec<String>> {
    winvd::get_desktops()?
        .iter()
        .map(|d| d.get_name())
        .collect()
}

pub fn rename(i: u32, name: &str) -> Result<()> {
    winvd::get_desktop(i).set_name(name)
}

pub fn create() -> Result<()> {
    winvd::create_desktop().map(|_| ())
}

pub fn pin(h: isize) -> Result<()> {
    winvd::pin_window(hwnd(h))
}

pub fn is_window_on(i: u32, h: isize) -> Result<bool> {
    winvd::is_window_on_desktop(i, hwnd(h))
}

/// Stops listening when dropped.
pub struct Listener {
    _events: DesktopEventThread,
}

/// Queues `Raw::DesktopChanged` for every desktop change, whatever caused it.
pub fn listen() -> Result<Listener> {
    let (tx, rx) = std::sync::mpsc::channel::<DesktopEvent>();
    let events = winvd::listen_desktop_events(tx)?;
    // Ends on its own once the listener thread drops the sender.
    std::thread::spawn(move || {
        for ev in rx {
            if let DesktopEvent::DesktopChanged { new, .. } = ev
                && let Ok(i) = new.get_index()
            {
                push(Raw::DesktopChanged(i));
            }
        }
    });
    Ok(Listener { _events: events })
}

/// Applies every step it can and returns a message for each one that failed.
pub fn apply_setup(steps: &[Setup]) -> Vec<String> {
    let mut errors = Vec::new();
    for s in steps {
        match s {
            Setup::Create(n) => {
                for _ in 0..*n {
                    if let Err(e) = create() {
                        errors.push(format!("creating a desktop failed: {e:?}"));
                        break;
                    }
                }
            }
            Setup::Rename { index, name } => {
                if let Err(e) = rename(*index, name) {
                    errors.push(format!("naming desktop {} failed: {e:?}", index + 1));
                }
            }
        }
    }
    errors
}
