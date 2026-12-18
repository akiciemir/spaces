use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use crate::keys::Action;

pub const WM_APP_WAKE: u32 = WM_APP + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCmd {
    Space(u8),
    Pause,
    OpenConfig,
    OpenLogs,
    Reload,
    Quit,
}

/// What the worker thread reports back: `Err` carries a message for the log and the tray.
pub type WorkerResult = Result<(), String>;

#[derive(Clone, Debug)]
pub enum Raw {
    Key(Action),
    /// 0-based index of the desktop now shown.
    DesktopChanged(u32),
    Reload,
    Tray(TrayCmd),
    WorkerDone(WorkerResult),
}

static QUEUE: Mutex<VecDeque<Raw>> = Mutex::new(VecDeque::new());
/// Hidden window that drains the queue on the main thread.
pub static WAKE: AtomicIsize = AtomicIsize::new(0);

/// Hooks, the tray, listeners and the worker only queue work and wake the main loop.
pub fn push(r: Raw) {
    let was_empty = {
        let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        q.push_back(r);
        q.len() == 1
    };
    let hwnd = WAKE.load(Ordering::Relaxed);
    if was_empty && hwnd != 0 {
        unsafe { PostMessageW(hwnd as _, WM_APP_WAKE, 0, 0) };
    }
}

pub fn drain() -> VecDeque<Raw> {
    std::mem::take(&mut *QUEUE.lock().unwrap_or_else(|e| e.into_inner()))
}
