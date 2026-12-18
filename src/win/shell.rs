//! Desktop folder, wallpaper, app launch and window lookup.

use std::ffi::OsStr;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Shell::{
    FOLDERID_Desktop, SHCNE_UPDATEDIR, SHCNF_PATHW, SHChangeNotify, SHGetKnownFolderPath,
    SHSetKnownFolderPath, ShellExecuteW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongPtrW, GetWindowThreadProcessId,
    IsWindowVisible, SW_SHOWNORMAL, WS_EX_TOOLWINDOW,
};

use crate::config::App;

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(Some(0)).collect()
}

fn hr(what: &str, hr: i32) -> io::Result<()> {
    if hr < 0 {
        Err(io::Error::other(format!(
            "{what} failed: HRESULT {hr:#010x}"
        )))
    } else {
        Ok(())
    }
}

pub fn desktop_path() -> io::Result<PathBuf> {
    let mut p = std::ptr::null_mut();
    let r = unsafe { SHGetKnownFolderPath(&FOLDERID_Desktop, 0, std::ptr::null_mut(), &mut p) };
    if r < 0 {
        unsafe { CoTaskMemFree(p as _) };
        return hr("SHGetKnownFolderPath", r).map(|_| PathBuf::new());
    }
    let len = (0..).take_while(|&i| unsafe { *p.add(i) } != 0).count();
    let s = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, len) });
    unsafe { CoTaskMemFree(p as _) };
    Ok(PathBuf::from(s))
}

/// Points the Desktop known folder at `p` (created if missing) and makes Explorer show it.
/// `SHChangeNotify` on the old and new folder is enough for Explorer to show the new one.
pub fn set_desktop_path(p: &Path) -> io::Result<()> {
    std::fs::create_dir_all(p)?;
    let old = desktop_path()?;
    let w = wide(p.as_os_str());
    hr("SHSetKnownFolderPath", unsafe {
        SHSetKnownFolderPath(&FOLDERID_Desktop, 0, std::ptr::null_mut(), w.as_ptr())
    })?;
    for dir in [&old, p] {
        let w = wide(dir.as_os_str());
        unsafe {
            SHChangeNotify(
                SHCNE_UPDATEDIR as i32,
                SHCNF_PATHW,
                w.as_ptr() as _,
                std::ptr::null(),
            )
        };
    }
    Ok(())
}

/// Sets the wallpaper of every monitor. On this Windows it applies to all desktops, so Spaces
/// calls it on each switch. The calling thread must have COM initialised.
pub fn set_wallpaper(p: &Path) -> io::Result<()> {
    use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
    use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};
    use windows::core::{HSTRING, PCWSTR};
    let err = |e: windows::core::Error| io::Error::other(format!("setting the wallpaper: {e}"));
    unsafe {
        let wp: IDesktopWallpaper =
            CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL).map_err(err)?;
        wp.SetWallpaper(PCWSTR::null(), &HSTRING::from(p.as_os_str()))
            .map_err(err)
    }
}

/// Starts the app the way Run (Win+R) would; it opens on the desktop being shown.
pub fn launch(app: &App) -> io::Result<()> {
    let verb = wide(OsStr::new("open"));
    let file = wide(OsStr::new(&app.run));
    let args = app.args.as_deref().map(|a| wide(OsStr::new(a)));
    let cwd = app.cwd.as_deref().map(|c| wide(c.as_os_str()));
    let ptr = |v: &Option<Vec<u16>>| v.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            ptr(&args),
            ptr(&cwd),
            SW_SHOWNORMAL,
        )
    };
    // ShellExecuteW reports success with a value above 32.
    if r as isize > 32 {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "starting \"{}\" failed (code {})",
            app.run, r as isize
        )))
    }
}

/// Whether the process image at `path` is `exe` (a file name such as `Code.exe`), ignoring case.
pub fn exe_matches(path: &Path, exe: &str) -> bool {
    path.file_name()
        .is_some_and(|f| f.to_string_lossy().to_lowercase() == exe.to_lowercase())
}

fn process_path(h: HWND) -> Option<PathBuf> {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, &mut pid) };
    let proc = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if proc.is_null() {
        return None;
    }
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    let ok =
        unsafe { QueryFullProcessImageNameW(proc, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len) };
    unsafe { CloseHandle(proc) };
    (ok != 0).then(|| PathBuf::from(String::from_utf16_lossy(&buf[..len as usize])))
}

/// Visible, unowned, non-tool top-level windows: the ones on the taskbar.
fn app_windows() -> Vec<HWND> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> i32 {
        let ex = unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } as u32;
        let shown = unsafe { IsWindowVisible(h) } != 0
            && unsafe { GetWindow(h, GW_OWNER) }.is_null()
            && ex & WS_EX_TOOLWINDOW == 0;
        if shown {
            unsafe { (*(out as *mut Vec<HWND>)).push(h) };
        }
        1
    }
    let mut list: Vec<HWND> = Vec::new();
    unsafe { EnumWindows(Some(each), &mut list as *mut Vec<HWND> as LPARAM) };
    list
}

/// Whether desktop `index` has a window of `exe`.
pub fn has_window(index: u32, exe: &str) -> bool {
    app_windows().into_iter().any(|h| {
        process_path(h).is_some_and(|p| exe_matches(&p, exe))
            && super::vd::is_window_on(index, h as isize).unwrap_or(false)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_window_matches_exe_case_insensitively() {
        let p = Path::new(r"C:\Program Files\Microsoft VS Code\Code.exe");
        assert!(exe_matches(p, "code.exe"));
        assert!(exe_matches(p, "Code.exe"));
        assert!(!exe_matches(p, "code"));
        assert!(!exe_matches(p, r"VS Code\Code.exe"));
        assert!(exe_matches(Path::new(r"C:\Araçlar\Ölçü.EXE"), "ölçü.exe"));
    }
}
