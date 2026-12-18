//! The running app: owns the config, hook, listener, worker and tray, and handles queued events
//! on the main thread.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, MB_ICONWARNING, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW,
    PostQuitMessage, SW_SHOWNORMAL, SetTimer,
};

use crate::config::{self, Config, space_folder};
use crate::i18n::{self, Text};
use crate::keys::{self, Action};
use crate::log;
use crate::state::{self, State};
use crate::switch::{self, Ctx, Effect, Switcher};
use crate::tray::Tray;
use crate::win::keyboard_hook::{self, KeyboardHook};
use crate::win::osd::OsdWindow;
use crate::win::queue::{Raw, TrayCmd};
use crate::win::{shell, vd};
use crate::worker::{self, Worker};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Logs the message and shows it in a box on a thread of its own, so nothing waits on it.
pub fn notify(title: &str, body: &str) {
    log::line(&format!("{title}: {body}"));
    let (title, body) = (wide(title), wide(body));
    std::thread::spawn(move || unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST,
        );
    });
}

fn open(target: &Path) {
    let (verb, path) = (wide("open"), wide(&target.to_string_lossy()));
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            path.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // 32 and below mean failure, usually no program is associated with .json or .log.
    if r as isize <= 32 {
        let notepad = wide("notepad.exe");
        unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                notepad.as_ptr(),
                path.as_ptr(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
    }
}

/// Timer id for the OSD fade on the hidden main window.
pub const OSD_TIMER: usize = 2;
/// About one frame at 60 Hz.
const OSD_FRAME_MS: u32 = 16;

fn start_osd_timer() {
    let wake = crate::win::queue::WAKE.load(std::sync::atomic::Ordering::Relaxed);
    unsafe { SetTimer(wake as _, OSD_TIMER, OSD_FRAME_MS, None) };
}

fn mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn home() -> PathBuf {
    std::env::var_os("USERPROFILE").map_or_else(|| PathBuf::from("."), PathBuf::from)
}

fn onedrive_redirected(original: &Path) -> bool {
    ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"]
        .iter()
        .filter_map(std::env::var_os)
        .any(|od| state::onedrive_redirected(original, Some(Path::new(&od))))
}

pub struct App {
    pub config: Config,
    path: PathBuf,
    state_path: PathBuf,
    mtime: Option<SystemTime>,
    pub paused: bool,
    unsupported: bool,
    ctx: Ctx,
    switcher: Switcher,
    worker: Worker,
    hook: Option<KeyboardHook>,
    listener: Option<vd::Listener>,
    tray: Option<Tray>,
    osd: Option<OsdWindow>,
}

impl App {
    pub fn start() -> App {
        let path = config::config_dir().join("config.json");
        let config = config::load_or_create(&path).unwrap_or_else(|e| {
            let tr = i18n::turkish(Config::default().language);
            notify(i18n::text(tr, Text::ConfigError), &e.to_string());
            Config::default()
        });
        let tr = i18n::turkish(config.language);
        let state_path = config::config_dir().join("state.json");
        let prev = state::load(&state_path);
        let home = home();
        // Unreadable Desktop path: fall back to the stock Desktop, which resolve_original
        // also uses when it cannot trust what it sees.
        let current = shell::desktop_path().unwrap_or_else(|e| {
            log::line(&format!("reading the Desktop path: {e}"));
            home.join("Desktop")
        });
        let original = state::resolve_original(prev.clone(), &current, &home);
        let folders_enabled = !onedrive_redirected(&original);
        if !folders_enabled {
            notify(i18n::text(tr, Text::Error), i18n::text(tr, Text::OneDrive));
        }
        let worker = Worker::spawn(original.clone());
        let mut app = App {
            config,
            mtime: mtime(&path),
            path,
            state_path,
            paused: false,
            unsupported: false,
            ctx: Ctx {
                home,
                original,
                folders_enabled,
            },
            switcher: Switcher::default(),
            worker,
            hook: None,
            listener: None,
            tray: None,
            osd: None,
        };
        app.osd = Some(OsdWindow::new(&app.config.osd));
        app.save_state(prev.as_ref());
        app.apply_keys();
        app.build_tray();
        app.hook = KeyboardHook::install()
            .inspect_err(|e| log::line(&format!("keyboard hook: {e}")))
            .ok();
        match vd::listen() {
            Ok(l) => app.listener = Some(l),
            Err(e) => app.unsupported(&format!("listening for desktop changes: {e:?}")),
        }
        app.setup_desktops();
        app.apply_current();
        log::line("started");
        app
    }

    fn tr(&self) -> bool {
        i18n::turkish(self.config.language)
    }

    fn folders(&self) -> Vec<(String, PathBuf)> {
        self.config
            .spaces
            .iter()
            .map(|s| {
                let folder = space_folder(s, &self.ctx.home, &self.ctx.original);
                (s.name.clone(), folder)
            })
            .collect()
    }

    /// Records the original Desktop and the folders in use, warning about spaces whose folder
    /// changed since last time. Old folders are left alone.
    fn save_state(&self, prev: Option<&State>) {
        let folders = self.folders();
        if self.ctx.folders_enabled
            && let Some(prev) = prev
        {
            for (old, _) in state::renamed(prev, &folders) {
                let tr = self.tr();
                let body = format!("{} {}", i18n::text(tr, Text::OldFolder), old.display());
                notify(i18n::text(tr, Text::Error), &body);
            }
        }
        let s = State {
            original: self.ctx.original.clone(),
            folders,
        };
        if let Err(e) = state::save(&self.state_path, &s) {
            log::line(&format!("saving state.json: {e}"));
        }
    }

    fn apply_keys(&self) {
        let (map, errors) = keys::keymap(&self.config.keys);
        keyboard_hook::set_map(map, self.config.spaces.len() as u8);
        for e in errors {
            log::line(&format!("keys: {e}"));
        }
    }

    fn build_tray(&mut self) {
        self.tray = None;
        let names: Vec<String> = self.config.spaces.iter().map(|s| s.name.clone()).collect();
        self.tray = Tray::build(self.tr(), &names, self.paused)
            .inspect_err(|e| log::line(&format!("tray: {e}")))
            .ok();
    }

    fn setup_desktops(&mut self) {
        let steps = vd::count().and_then(|n| Ok((n, vd::names()?)));
        match steps {
            Ok((count, names)) => {
                for e in vd::apply_setup(&switch::setup(&self.config, count, &names)) {
                    log::line(&e);
                }
            }
            Err(e) => self.unsupported(&format!("reading desktops: {e:?}")),
        }
    }

    /// Applies the shown desktop's space without the OSD: at start, after a crash, on reload.
    fn apply_current(&mut self) {
        if self.unsupported {
            return;
        }
        match vd::current() {
            Ok(i) => {
                let effects = self
                    .switcher
                    .startup(&self.config, &self.ctx, i, &shell::has_window);
                self.worker.run(effects);
            }
            Err(e) => self.unsupported(&format!("reading the current desktop: {e:?}")),
        }
    }

    /// Windows changed the virtual desktop API: give the keys back, restore the Desktop folder
    /// and stay in the tray.
    fn unsupported(&mut self, why: &str) {
        if self.unsupported {
            return;
        }
        self.unsupported = true;
        self.hook = None;
        self.listener = None;
        self.worker.run(self.switcher.quit(&self.ctx));
        log::line(why);
        let tr = self.tr();
        notify(
            i18n::text(tr, Text::Error),
            i18n::text(tr, Text::Unsupported),
        );
    }

    fn vd_call(&mut self, what: &str, r: winvd::Result<()>) {
        if let Err(e) = r {
            self.unsupported(&format!("{what}: {e:?}"));
        }
    }

    fn switch_to(&mut self, n: u8) {
        if self.unsupported || usize::from(n) > self.config.spaces.len() {
            return;
        }
        let r = vd::switch(u32::from(n) - 1);
        self.vd_call("switching desktop", r);
    }

    fn move_to(&mut self, n: u8) {
        if self.unsupported || usize::from(n) > self.config.spaces.len() {
            return;
        }
        let h = unsafe { GetForegroundWindow() } as isize;
        // Windows run as administrator refuse to move (UIPI); that is not an API failure.
        if let Err(e) = vd::move_window(h, u32::from(n) - 1) {
            log::line(&format!("moving window to space {n}: {e:?}"));
            return;
        }
        if self.config.follow {
            self.switch_to(n);
        }
    }

    fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        keyboard_hook::set_paused(self.paused);
        log::line(if self.paused { "paused" } else { "resumed" });
        if let Some(t) = &self.tray {
            t.set_paused(self.tr(), self.paused);
        }
    }

    /// Reloads `config.json`; with `force` false only when the file changed. An invalid file
    /// keeps the last good config.
    pub fn reload(&mut self, force: bool) {
        let now = mtime(&self.path);
        if !force && now.is_some() && now == self.mtime {
            return;
        }
        self.mtime = now;
        match config::load_or_create(&self.path) {
            Ok(c) => {
                let prev = State {
                    original: self.ctx.original.clone(),
                    folders: self.folders(),
                };
                self.config = c;
                if let Some(w) = self.osd.as_mut() {
                    w.set_config(&self.config.osd);
                }
                self.save_state(Some(&prev));
                self.apply_keys();
                self.build_tray();
                if !self.unsupported {
                    self.setup_desktops();
                    self.apply_current();
                }
                log::line("config reloaded");
            }
            Err(e) => notify(i18n::text(self.tr(), Text::ConfigError), &e.to_string()),
        }
    }

    /// Restores the Desktop folder before returning, then ends the message loop.
    pub fn quit(&mut self) {
        self.hook = None;
        self.listener = None;
        for e in self.switcher.quit(&self.ctx) {
            if let Err(msg) = worker::apply(&e, &self.ctx.original) {
                log::line(&format!("on quit: {msg}"));
            }
        }
        self.tray = None;
        log::line("stopped");
        unsafe { PostQuitMessage(0) };
    }

    /// Advances the OSD fade; false once it is hidden and the timer can stop.
    pub fn osd_tick(&mut self) -> bool {
        self.osd.as_mut().is_some_and(|w| {
            w.tick();
            w.visible()
        })
    }

    /// Returns true once the app has quit.
    pub fn handle(&mut self, r: Raw) -> bool {
        match r {
            Raw::Tray(TrayCmd::Quit) => {
                self.quit();
                return true;
            }
            Raw::Tray(TrayCmd::OpenConfig) => open(&self.path),
            Raw::Tray(TrayCmd::OpenLogs) => open(&log::path()),
            Raw::Tray(TrayCmd::Pause) | Raw::Key(Action::Pause) => self.toggle_pause(),
            Raw::Tray(TrayCmd::Reload) | Raw::Key(Action::Reload) | Raw::Reload => {
                self.reload(true)
            }
            Raw::Tray(TrayCmd::Space(n)) => self.switch_to(n),
            Raw::Key(Action::Space(n)) => self.switch_to(n),
            Raw::Key(Action::Move(n)) => self.move_to(n),
            // Effects come from the desktop change itself, so Win+Tab and the keys take the
            // same path.
            Raw::DesktopChanged(i) if !self.unsupported => {
                let effects = self
                    .switcher
                    .changed(&self.config, &self.ctx, i, &shell::has_window);
                let (osd, rest): (Vec<Effect>, Vec<Effect>) = effects
                    .into_iter()
                    .partition(|e| matches!(e, Effect::Osd { .. }));
                // The OSD first, so it is not held up by the worker.
                for e in osd {
                    if let (Effect::Osd { index, name }, Some(w)) = (e, self.osd.as_mut()) {
                        w.show(index, &name);
                        start_osd_timer();
                    }
                }
                self.worker.run(rest);
            }
            Raw::DesktopChanged(_) => {}
            Raw::WorkerDone(Err(msg)) => notify(i18n::text(self.tr(), Text::Error), &msg),
            Raw::WorkerDone(Ok(())) => {}
        }
        false
    }
}
