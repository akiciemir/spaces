//! The switch indicator: a small dark box with the space number and name that fades in and out.

use std::sync::Mutex;
use std::time::Instant;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateRoundRectRgn, CreateSolidBrush, DT_CALCRECT, DT_CENTER,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW, EndPaint, FillRect, GetDC,
    GetMonitorInfoW, HFONT, InvalidateRect, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
    MonitorFromWindow, PAINTSTRUCT, ReleaseDC, SelectObject, SetBkMode, SetTextColor, SetWindowRgn,
    TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetForegroundWindow, HWND_TOPMOST, LWA_ALPHA, RegisterClassW,
    SW_HIDE, SWP_NOACTIVATE, SWP_SHOWWINDOW, SetLayeredWindowAttributes, SetWindowPos, ShowWindow,
    WM_PAINT, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::config::{Color, Osd};

/// Opacity `elapsed_ms` after the OSD appeared: fades in over `anim_ms`, holds, fades out so it
/// is gone at `duration_ms`.
pub fn alpha_at(elapsed_ms: u32, cfg: &Osd) -> u8 {
    let (d, a) = (cfg.duration_ms, cfg.anim_ms);
    if elapsed_ms >= d {
        return 0;
    }
    let ramp = |t: u32| (255 * t / a.max(1)).min(255) as u8;
    if a == 0 {
        255
    } else if elapsed_ms < a {
        ramp(elapsed_ms)
    } else if elapsed_ms > d - a {
        ramp(d - elapsed_ms)
    } else {
        255
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn colorref(Color(r, g, b, _): Color) -> u32 {
    u32::from(r) | u32::from(g) << 8 | u32::from(b) << 16
}

/// What WM_PAINT draws; there is one OSD window per process.
struct Paint {
    text: Vec<u16>,
    font: HFONT,
    background: Color,
    foreground: Color,
}

// HFONT is a GDI handle used only from the main thread.
unsafe impl Send for Paint {}

static PAINT: Mutex<Option<Paint>> = Mutex::new(None);

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg != WM_PAINT {
        return unsafe { DefWindowProcW(h, msg, wp, lp) };
    }
    let mut ps: PAINTSTRUCT = unsafe { std::mem::zeroed() };
    let dc = unsafe { BeginPaint(h, &mut ps) };
    if let Some(p) = PAINT.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        let mut rc = ps.rcPaint;
        unsafe {
            let brush = CreateSolidBrush(colorref(p.background));
            FillRect(dc, &rc, brush);
            DeleteObject(brush);
            SelectObject(dc, p.font);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, colorref(p.foreground));
            DrawTextW(
                dc,
                p.text.as_mut_ptr(),
                -1,
                &mut rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        }
    }
    unsafe { EndPaint(h, &ps) };
    0
}

pub struct OsdWindow {
    hwnd: HWND,
    cfg: Osd,
    shown: Option<Instant>,
}

impl OsdWindow {
    pub fn new(cfg: &Osd) -> OsdWindow {
        let class = wide("SpacesOsd");
        let module = unsafe { GetModuleHandleW(std::ptr::null()) };
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: module,
            lpszClassName: class.as_ptr(),
            ..unsafe { std::mem::zeroed() }
        };
        unsafe { RegisterClassW(&wc) };
        let title = wide("Spaces OSD");
        // Click-through, never focused, above everything.
        let ex =
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE;
        let hwnd = unsafe {
            CreateWindowExW(
                ex,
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
        };
        // Shown on whatever desktop the switch lands on.
        if let Err(e) = super::vd::pin(hwnd as isize) {
            crate::log::line(&format!("pinning the OSD: {e:?}"));
        }
        OsdWindow {
            hwnd,
            cfg: cfg.clone(),
            shown: None,
        }
    }

    pub fn set_config(&mut self, cfg: &Osd) {
        self.cfg = cfg.clone();
    }

    /// Shows the OSD on the monitor of the active window. A switch during a fade restarts it in
    /// place.
    pub fn show(&mut self, index: u32, name: &str) {
        if !self.cfg.enabled || self.hwnd.is_null() {
            return;
        }
        let monitor = unsafe { MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY) };
        let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        unsafe { GetMonitorInfoW(monitor, &mut mi) };
        let (mut dpi, mut dpi_y) = (96, 96);
        unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y) };
        let scale = |v: u32| (v * dpi / 96) as i32;

        let face = wide(&self.cfg.font);
        let font = unsafe {
            CreateFontW(
                -scale(self.cfg.size),
                0,
                0,
                0,
                600,
                0,
                0,
                0,
                0,
                0,
                0,
                5, // CLEARTYPE_QUALITY
                0,
                face.as_ptr(),
            )
        };
        let mut text = wide(&format!("{}  {name}", index + 1));
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        unsafe {
            let dc = GetDC(self.hwnd);
            let old = SelectObject(dc, font);
            DrawTextW(
                dc,
                text.as_mut_ptr(),
                -1,
                &mut rc,
                DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
            );
            SelectObject(dc, old);
            ReleaseDC(self.hwnd, dc);
        }
        let (pad_x, pad_y) = (scale(self.cfg.size), scale(self.cfg.size / 2));
        let (w, h) = (rc.right + 2 * pad_x, rc.bottom + 2 * pad_y);
        let work = mi.rcWork;
        let x = work.left + (work.right - work.left - w) / 2;
        let y = work.top + (work.bottom - work.top - h) / 2;

        let previous = PAINT
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .replace(Paint {
                text,
                font,
                background: self.cfg.background,
                foreground: self.cfg.foreground,
            });
        if let Some(p) = previous {
            unsafe { DeleteObject(p.font) };
        }
        let corner = scale(self.cfg.corner) * 2;
        unsafe {
            // The window owns the region after SetWindowRgn.
            SetWindowRgn(
                self.hwnd,
                CreateRoundRectRgn(0, 0, w + 1, h + 1, corner, corner),
                0,
            );
            SetLayeredWindowAttributes(self.hwnd, 0, 0, LWA_ALPHA);
            SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            InvalidateRect(self.hwnd, std::ptr::null(), 1);
        }
        self.shown = Some(Instant::now());
        self.tick();
    }

    pub fn visible(&self) -> bool {
        self.shown.is_some()
    }

    /// Called on the OSD timer: sets the opacity for now, hides the window when the fade is over.
    pub fn tick(&mut self) {
        let Some(start) = self.shown else { return };
        let elapsed = start.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
        let a = alpha_at(elapsed, &self.cfg);
        // The background colour's own alpha scales the whole box.
        let a = (u32::from(a) * u32::from(self.cfg.background.3) / 255) as u8;
        unsafe { SetLayeredWindowAttributes(self.hwnd, 0, a, LWA_ALPHA) };
        if elapsed >= self.cfg.duration_ms {
            unsafe { ShowWindow(self.hwnd, SW_HIDE) };
            self.shown = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_curve() {
        let cfg = Osd {
            duration_ms: 600,
            anim_ms: 200,
            ..Osd::default()
        };
        assert_eq!(alpha_at(0, &cfg), 0);
        assert!((126..=128).contains(&alpha_at(100, &cfg)));
        assert_eq!(alpha_at(200, &cfg), 255);
        assert_eq!(alpha_at(300, &cfg), 255);
        assert!((126..=128).contains(&alpha_at(500, &cfg)));
        assert_eq!(alpha_at(600, &cfg), 0);
        assert_eq!(alpha_at(9999, &cfg), 0);
        let instant = Osd {
            duration_ms: 600,
            anim_ms: 0,
            ..Osd::default()
        };
        assert_eq!(alpha_at(0, &instant), 255);
        assert_eq!(alpha_at(600, &instant), 0);
    }
}
