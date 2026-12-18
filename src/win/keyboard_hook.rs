use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU16, Ordering};

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use super::queue::{Raw, push};
use crate::keys::{ALT, Action, CTRL, Chord, SHIFT, WIN, lookup};

/// An unassigned virtual key: tapping it stops a released Win or Alt from opening Start or the
/// menu bar after a swallowed chord.
const MASK_KEY: u16 = 0xE8;

static MAP: Mutex<Vec<(Chord, Action)>> = Mutex::new(Vec::new());
static PAUSED: AtomicBool = AtomicBool::new(false);
static SPACES: AtomicU8 = AtomicU8::new(0);
static HELD: AtomicU16 = AtomicU16::new(0);

/// What the hook does with a chord: `None` lets it through to Windows.
pub fn decide(map: &[(Chord, Action)], chord: Chord, paused: bool, spaces: u8) -> Option<Action> {
    lookup(map, chord, paused, spaces)
}

pub fn set_map(map: Vec<(Chord, Action)>, spaces: u8) {
    *MAP.lock().unwrap_or_else(|e| e.into_inner()) = map;
    SPACES.store(spaces, Ordering::Relaxed);
}

pub fn set_paused(paused: bool) {
    PAUSED.store(paused, Ordering::Relaxed);
}

pub struct KeyboardHook(HHOOK);

impl KeyboardHook {
    pub fn install() -> std::io::Result<KeyboardHook> {
        let module = unsafe { GetModuleHandleW(std::ptr::null()) };
        let h = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(callback), module, 0) };
        if h.is_null() {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(KeyboardHook(h))
        }
    }
}

impl Drop for KeyboardHook {
    fn drop(&mut self) {
        unsafe { UnhookWindowsHookEx(self.0) };
    }
}

fn down(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(i32::from(vk)) < 0 }
}

fn held_mods() -> u8 {
    let mut m = 0;
    for (vk, bit) in [(VK_CONTROL, CTRL), (VK_MENU, ALT), (VK_SHIFT, SHIFT)] {
        if down(vk) {
            m |= bit;
        }
    }
    if down(VK_LWIN) || down(VK_RWIN) {
        m |= WIN;
    }
    m
}

fn send_mask_key() {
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
}

// Runs on every key press system-wide: only matching and queueing happen here, since
// Windows silently drops a low-level hook that answers too slowly.
unsafe extern "system" fn callback(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        let vk = kb.vkCode as u16;
        let msg = wparam as u32;
        let ours = vk == MASK_KEY;
        if !ours && (msg == WM_KEYUP || msg == WM_SYSKEYUP) && HELD.load(Ordering::Relaxed) == vk {
            HELD.store(0, Ordering::Relaxed);
            return 1;
        }
        if !ours && (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN) {
            let mods = held_mods();
            let action = {
                let map = MAP.lock().unwrap_or_else(|e| e.into_inner());
                decide(
                    &map,
                    Chord { mods, vk },
                    PAUSED.load(Ordering::Relaxed),
                    SPACES.load(Ordering::Relaxed),
                )
            };
            if let Some(action) = action {
                let repeat = HELD.swap(vk, Ordering::Relaxed) == vk;
                if !repeat {
                    if mods & (WIN | ALT) != 0 {
                        send_mask_key();
                    }
                    push(Raw::Key(action));
                }
                return 1;
            }
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{default_keys, keymap, parse_chord};

    #[test]
    fn hook_lookup_respects_space_count() {
        let (map, _) = keymap(&default_keys());
        let c = |s| parse_chord(s).unwrap();
        assert_eq!(decide(&map, c("win+2"), false, 2), Some(Action::Space(2)));
        assert_eq!(decide(&map, c("win+3"), false, 2), None);
        assert_eq!(decide(&map, c("win+shift+3"), false, 2), None);
        assert_eq!(decide(&map, c("win+2"), true, 2), None);
        assert_eq!(decide(&map, c("win+a"), false, 9), None);
    }
}
