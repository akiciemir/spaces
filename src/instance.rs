use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects,
};

use crate::win::queue::{Raw, TrayCmd, push};

pub const QUIT_ARG: &str = "--quit";

fn event(name: &str) -> HANDLE {
    let name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) }
}

/// False when this process should exit: Spaces already runs (it is told to reload its
/// config, or to quit with `--quit`), or `--quit` found nothing to stop.
pub fn claim(quit: bool) -> bool {
    let reload = event("Local\\spaces-reload");
    let running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    let stop = event("Local\\spaces-quit");
    if reload.is_null() || stop.is_null() {
        return !quit;
    }
    if running || quit {
        unsafe {
            if running {
                SetEvent(if quit { stop } else { reload });
            }
            CloseHandle(reload);
            CloseHandle(stop);
        }
        return false;
    }
    // The handles stay open for the life of the process.
    let handles = [reload as usize, stop as usize];
    std::thread::spawn(move || {
        let handles = handles.map(|h| h as HANDLE);
        loop {
            match unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, INFINITE) } {
                WAIT_OBJECT_0 => push(Raw::Reload),
                w if w == WAIT_OBJECT_0 + 1 => push(Raw::Tray(TrayCmd::Quit)),
                _ => break,
            }
        }
    });
    true
}
