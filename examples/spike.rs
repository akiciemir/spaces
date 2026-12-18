//! Live checks of the Windows behaviour Spaces depends on. Every subcommand prints its result.
//!
//! spike info | switch N | move N | name N TEXT | wallpaper N PATH | create | events
//! spike folder PATH [1|2|3] [--keep] | pin HWND | hook
//!
//! N is 1-based, like Spaces' own keys.

use std::ffi::OsStr;
use std::io::BufRead;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VK_LWIN, VK_RWIN,
};
use windows_sys::Win32::UI::Shell::{
    FOLDERID_Desktop, SHCNE_UPDATEDIR, SHCNF_PATHW, SHChangeNotify, SHGetKnownFolderPath,
    SHSetKnownFolderPath,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, EnumWindows, FindWindowExW, FindWindowW, GetForegroundWindow,
    HC_ACTION, KBDLLHOOKSTRUCT, MSG, PM_REMOVE, PeekMessageW, SendMessageW, SetWindowsHookExW,
    TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_COMMAND, WM_KEYDOWN, WM_KEYUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use spaces::win::{queue, vd};

type Res = Result<(), String>;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = match a.as_slice() {
        ["info"] => info(),
        ["switch", n] => idx(n).and_then(|i| winvd::switch_desktop(i).map_err(e)),
        ["move", n] => mv(n),
        ["name", n, text] => idx(n).and_then(|i| winvd::get_desktop(i).set_name(text).map_err(e)),
        ["wallpaper", n, p] => {
            idx(n).and_then(|i| winvd::get_desktop(i).set_wallpaper(p).map_err(e))
        }
        ["wallpaper-now", p] => wallpaper_now(p),
        ["create"] => winvd::create_desktop()
            .and_then(|d| d.get_index())
            .map(|i| println!("created desktop {}", i + 1))
            .map_err(e),
        ["events"] => events(),
        ["folder", p, rest @ ..] => folder(Path::new(p), rest),
        ["pin", h] => pin(h),
        ["shell-folder", p] => shell_folder(Path::new(p)),
        ["hook"] => hook(),
        _ => Err(
            "usage: spike info | switch N | move N | name N TEXT | wallpaper N PATH | wallpaper-now PATH | create | \
             events | folder PATH [1|2|3] [--keep] | shell-folder PATH | pin HWND | hook"
                .into(),
        ),
    };
    match r {
        Ok(()) => println!("OK"),
        Err(m) => {
            println!("FAIL: {m}");
            std::process::exit(1);
        }
    }
}

fn e(err: winvd::Error) -> String {
    format!("{err:?}")
}

fn idx(n: &str) -> Result<u32, String> {
    match n.parse::<u32>() {
        Ok(n) if n >= 1 => Ok(n - 1),
        _ => Err(format!("bad desktop number {n:?}")),
    }
}

fn vd_hwnd(h: HWND) -> windows::Win32::Foundation::HWND {
    windows::Win32::Foundation::HWND(h)
}

fn info() -> Res {
    let count = vd::count().map_err(e)?;
    let cur = vd::current().map_err(e)?;
    println!("count={count} current={}", cur + 1);
    for (i, name) in vd::names().map_err(e)?.iter().enumerate() {
        println!("  {}: name={name:?}", i + 1);
    }
    Ok(())
}

// The documented API: sets the wallpaper of the desktop being shown, on every monitor.
fn wallpaper_now(p: &str) -> Res {
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};
    use windows::core::{HSTRING, PCWSTR};
    let t = Instant::now();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let wp: IDesktopWallpaper =
            CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL).map_err(|x| x.to_string())?;
        wp.SetWallpaper(PCWSTR::null(), &HSTRING::from(p))
            .map_err(|x| x.to_string())?;
    }
    println!("set in {} ms", t.elapsed().as_millis());
    Ok(())
}

fn mv(n: &str) -> Res {
    let i = idx(n)?;
    println!("focus the window to move; moving in 3 s");
    std::thread::sleep(Duration::from_secs(3));
    let h = unsafe { GetForegroundWindow() };
    println!("foreground hwnd={}", h as isize);
    winvd::move_window_to_desktop(i, &vd_hwnd(h)).map_err(e)
}

// Goes through Spaces' own listener and queue, as the app does.
fn events() -> Res {
    let _listener = vd::listen().map_err(e)?;
    println!("listening 30 s: switch with Win+Tab and Win+Ctrl+Left/Right");
    let end = Instant::now() + Duration::from_secs(30);
    while Instant::now() < end {
        for raw in queue::drain() {
            if let queue::Raw::DesktopChanged(i) = raw {
                println!("changed -> {}", i + 1);
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(Some(0)).collect()
}

fn desktop_path() -> Result<PathBuf, String> {
    let mut p = std::ptr::null_mut();
    let hr = unsafe { SHGetKnownFolderPath(&FOLDERID_Desktop, 0, std::ptr::null_mut(), &mut p) };
    if hr < 0 {
        return Err(format!("SHGetKnownFolderPath hr={hr:#x}"));
    }
    let len = (0..).take_while(|&i| unsafe { *p.add(i) } != 0).count();
    let s = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, len) });
    unsafe { CoTaskMemFree(p as _) };
    Ok(PathBuf::from(s))
}

fn set_desktop(p: &Path) -> Res {
    let w = wide(p.as_os_str());
    let hr =
        unsafe { SHSetKnownFolderPath(&FOLDERID_Desktop, 0, std::ptr::null_mut(), w.as_ptr()) };
    if hr < 0 {
        Err(format!("SHSetKnownFolderPath hr={hr:#x}"))
    } else {
        Ok(())
    }
}

fn refresh(old: &Path, new: &Path, level: u8) {
    for p in [old, new] {
        let w = wide(p.as_os_str());
        unsafe {
            SHChangeNotify(
                SHCNE_UPDATEDIR as i32,
                SHCNF_PATHW,
                w.as_ptr() as _,
                std::ptr::null(),
            )
        };
    }
    if level >= 2 {
        let v = defview();
        println!("SHELLDLL_DefView hwnd={}", v as isize);
        if !v.is_null() {
            unsafe { SendMessageW(v, WM_COMMAND, 0x7103, 0) };
        }
    }
    if level >= 3 {
        let _ = std::process::Command::new("taskkill")
            .args(["/f", "/im", "explorer.exe"])
            .status();
        std::thread::sleep(Duration::from_millis(500));
        let _ = std::process::Command::new("explorer.exe").spawn();
    }
}

// The desktop list view lives under Progman, or under a WorkerW once a wallpaper slideshow ran.
fn defview() -> HWND {
    let class = |s: &str| wide(OsStr::new(s));
    let dv = class("SHELLDLL_DefView");
    let progman = unsafe { FindWindowW(class("Progman").as_ptr(), std::ptr::null()) };
    let v = unsafe { FindWindowExW(progman, std::ptr::null_mut(), dv.as_ptr(), std::ptr::null()) };
    if !v.is_null() {
        return v;
    }
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> i32 {
        let dv = wide(OsStr::new("SHELLDLL_DefView"));
        let v = unsafe { FindWindowExW(h, std::ptr::null_mut(), dv.as_ptr(), std::ptr::null()) };
        if v.is_null() {
            1
        } else {
            unsafe { *(out as *mut HWND) = v };
            0
        }
    }
    let mut found: HWND = std::ptr::null_mut();
    unsafe { EnumWindows(Some(each), &mut found as *mut HWND as LPARAM) };
    found
}

fn folder(p: &Path, rest: &[&str]) -> Res {
    let level = rest.iter().find_map(|s| s.parse::<u8>().ok()).unwrap_or(1);
    let keep = rest.contains(&"--keep");
    if !p.is_absolute() {
        return Err("PATH must be absolute".into());
    }
    std::fs::create_dir_all(p).map_err(|x| x.to_string())?;
    let original = desktop_path()?;
    println!("original={}", original.display());
    let t = Instant::now();
    set_desktop(p)?;
    refresh(&original, p, level);
    println!(
        "set + refresh level {level} took {} ms",
        t.elapsed().as_millis()
    );
    println!("now={}", desktop_path()?.display());
    println!("look at the desktop, then press Enter");
    let _ = std::io::stdin().lock().lines().next();
    if !keep {
        set_desktop(&original)?;
        refresh(p, &original, level.min(2));
        println!("restored={}", desktop_path()?.display());
    }
    Ok(())
}

// Spaces' own shell layer: switch the Desktop, wait 2 s, restore.
fn shell_folder(p: &Path) -> Res {
    use spaces::win::shell;
    let original = shell::desktop_path().map_err(|x| x.to_string())?;
    let t = Instant::now();
    shell::set_desktop_path(p).map_err(|x| x.to_string())?;
    println!("set in {} ms", t.elapsed().as_millis());
    let now = shell::desktop_path().map_err(|x| x.to_string())?;
    println!("now={} same={}", now.display(), now == p);
    std::thread::sleep(Duration::from_secs(2));
    shell::set_desktop_path(&original).map_err(|x| x.to_string())?;
    println!(
        "restored={}",
        shell::desktop_path().map_err(|x| x.to_string())?.display()
    );
    Ok(())
}

fn pin(h: &str) -> Res {
    let h: isize = h.parse().map_err(|_| format!("bad hwnd {h:?}"))?;
    let h = vd_hwnd(h as HWND);
    winvd::pin_window(h).map_err(e)?;
    println!("pinned={:?}", winvd::is_pinned_window(h));
    Ok(())
}

const MASK_KEY: u16 = 0xE8;
static CAUGHT: AtomicU32 = AtomicU32::new(0);
static HELD: AtomicBool = AtomicBool::new(false);

fn win_down() -> bool {
    unsafe { GetAsyncKeyState(i32::from(VK_LWIN)) < 0 || GetAsyncKeyState(i32::from(VK_RWIN)) < 0 }
}

// Mirrors Tile's hook: swallow the chord and tap an unassigned key so releasing Win does not
// open Start.
unsafe extern "system" fn hook_cb(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        let vk = kb.vkCode as u16;
        let msg = wparam as u32;
        if vk == u16::from(b'1') {
            if (msg == WM_KEYUP || msg == WM_SYSKEYUP) && HELD.swap(false, Ordering::Relaxed) {
                return 1;
            }
            if (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN) && win_down() {
                if !HELD.swap(true, Ordering::Relaxed) {
                    let input = |flags| INPUT {
                        r#type: INPUT_KEYBOARD,
                        Anonymous: INPUT_0 {
                            ki: KEYBDINPUT {
                                wVk: MASK_KEY,
                                wScan: 0,
                                dwFlags: flags,
                                time: 0,
                                dwExtraInfo: 0,
                            },
                        },
                    };
                    let inputs = [input(0), input(KEYEVENTF_KEYUP)];
                    unsafe { SendInput(2, inputs.as_ptr(), size_of::<INPUT>() as i32) };
                    CAUGHT.fetch_add(1, Ordering::Relaxed);
                }
                return 1;
            }
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

fn hook() -> Res {
    let module = unsafe { GetModuleHandleW(std::ptr::null()) };
    let h = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_cb), module, 0) };
    if h.is_null() {
        return Err(format!(
            "SetWindowsHookExW: {}",
            std::io::Error::last_os_error()
        ));
    }
    println!("press Win+1 a few times in 20 s; the taskbar's first app must NOT open");
    let end = Instant::now() + Duration::from_secs(20);
    let mut seen = 0;
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while Instant::now() < end {
        while unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let c = CAUGHT.load(Ordering::Relaxed);
        if c != seen {
            seen = c;
            println!("caught Win+1 (#{c})");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    unsafe { UnhookWindowsHookEx(h) };
    println!("caught {seen} time(s)");
    Ok(())
}
