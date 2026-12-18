#![windows_subsystem = "windows"]

use std::cell::RefCell;
use std::sync::atomic::Ordering;

use spaces::app::{App, OSD_TIMER};
use spaces::win::queue::{self, WM_APP_WAKE};
use spaces::{instance, log};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, KillTimer, MSG, PostMessageW,
    RegisterClassW, SetTimer, TranslateMessage, WM_CLOSE, WM_ENDSESSION, WM_TIMER, WNDCLASSW,
    WS_EX_TOOLWINDOW, WS_POPUP,
};

const CONFIG_TIMER: usize = 1;

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|cell| {
        let mut guard = cell.try_borrow_mut().ok()?;
        guard.as_mut().map(f)
    })
}

fn process_queue() {
    for raw in queue::drain() {
        if with_app(|app| app.handle(raw)) == Some(true) {
            return;
        }
    }
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // WM_CLOSE comes from `taskkill /IM spaces.exe` (no /F); WM_ENDSESSION from sign-out.
    // Both restore the Desktop folder before Spaces goes.
    let watched =
        matches!(msg, WM_APP_WAKE | WM_TIMER | WM_CLOSE) || (msg == WM_ENDSESSION && wp != 0);
    if !watched {
        return unsafe { DefWindowProcW(h, msg, wp, lp) };
    }
    // A call made during an update can deliver messages here; retry them afterwards.
    if APP.with(|c| c.try_borrow_mut().is_err()) {
        if msg == WM_APP_WAKE || msg == WM_CLOSE {
            unsafe { PostMessageW(h, msg, wp, lp) };
        }
        return 0;
    }
    match msg {
        WM_APP_WAKE => process_queue(),
        WM_TIMER if wp == OSD_TIMER => {
            if with_app(App::osd_tick) != Some(true) {
                unsafe { KillTimer(h, OSD_TIMER) };
            }
        }
        WM_TIMER => {
            with_app(|app| app.reload(false));
        }
        _ => {
            with_app(App::quit);
        }
    }
    0
}

fn hidden_window() -> HWND {
    let class = wide("SpacesHidden");
    let module = unsafe { GetModuleHandleW(std::ptr::null()) };
    let wc = WNDCLASSW {
        lpfnWndProc: Some(wndproc),
        hInstance: module,
        lpszClassName: class.as_ptr(),
        ..unsafe { std::mem::zeroed() }
    };
    unsafe { RegisterClassW(&wc) };
    let title = wide("Spaces");
    // A real top-level window: message-only windows miss the end-session broadcast.
    unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            module,
            std::ptr::null(),
        )
    }
}

fn main() {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let quit = std::env::args().any(|a| a == instance::QUIT_ARG);
    if !instance::claim(quit) {
        return;
    }
    let hwnd = hidden_window();
    queue::WAKE.store(hwnd as isize, Ordering::Relaxed);

    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::line(&format!("panic: {info}"));
        default_hook(info);
    }));

    APP.set(Some(App::start()));
    unsafe { SetTimer(hwnd, CONFIG_TIMER, 1000, None) };
    // Events queued while starting.
    process_queue();

    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
