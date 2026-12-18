//! What a desktop change means for Spaces, without touching Windows.

use std::collections::HashSet;
use std::path::PathBuf;

use crate::config::{App, Config, Launch, space_folder};

pub struct Ctx {
    pub home: PathBuf,
    pub original: PathBuf,
    pub folders_enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Windows' wallpaper is shared by all desktops here, so it is set on every switch.
    Wallpaper(PathBuf),
    SetFolder(PathBuf),
    RestoreFolder,
    DeskletLayout(String),
    Launch(App),
    Osd {
        index: u32,
        name: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setup {
    /// Add this many desktops at the end.
    Create(u32),
    Rename {
        index: u32,
        name: String,
    },
}

/// Desktops to add and names to give so the desktops match the config.
/// Desktops are never removed, and a name the user gave is kept.
pub fn setup(cfg: &Config, count: u32, names: &[String]) -> Vec<Setup> {
    let want = cfg.spaces.len() as u32;
    let mut out = Vec::new();
    if want > count {
        out.push(Setup::Create(want - count));
    }
    for (i, space) in cfg.spaces.iter().enumerate() {
        let index = i as u32;
        let current = names.get(i).map_or("", String::as_str);
        if current != space.name && is_default_name(current, index) {
            out.push(Setup::Rename {
                index,
                name: space.name.clone(),
            });
        }
    }
    out
}

/// Empty, or one word and the desktop's number ("Desktop 2", "Masaüstü 2"), whatever the
/// Windows language.
pub fn is_default_name(name: &str, index: u32) -> bool {
    let words: Vec<&str> = name.split_whitespace().collect();
    match words.as_slice() {
        [] => true,
        [_, n] => n.parse::<u32>() == Ok(index + 1),
        _ => false,
    }
}

#[derive(Default)]
pub struct Switcher {
    visited: HashSet<u32>,
}

impl Switcher {
    pub fn changed(
        &mut self,
        cfg: &Config,
        ctx: &Ctx,
        index: u32,
        has_window: &dyn Fn(u32, &str) -> bool,
    ) -> Vec<Effect> {
        let mut out = self.startup(cfg, ctx, index, has_window);
        if let Some(space) = cfg.spaces.get(index as usize) {
            out.push(Effect::Osd {
                index,
                name: space.name.clone(),
            });
        }
        out
    }

    /// Same as `changed` without the OSD: used when Spaces starts, also after a crash.
    pub fn startup(
        &mut self,
        cfg: &Config,
        ctx: &Ctx,
        index: u32,
        has_window: &dyn Fn(u32, &str) -> bool,
    ) -> Vec<Effect> {
        let Some(space) = cfg.spaces.get(index as usize) else {
            return Vec::new();
        };
        let first = self.visited.insert(index);
        let mut out = Vec::new();
        if let Some(path) = &space.wallpaper {
            out.push(Effect::Wallpaper(path.clone()));
        }
        if ctx.folders_enabled {
            out.push(Effect::SetFolder(space_folder(
                space,
                &ctx.home,
                &ctx.original,
            )));
        }
        if let Some(layout) = &space.desklet {
            out.push(Effect::DeskletLayout(layout.clone()));
        }
        if first || cfg.launch == Launch::Always {
            out.extend(
                space
                    .apps
                    .iter()
                    .filter(|a| !has_window(index, &a.exe))
                    .map(|a| Effect::Launch(a.clone())),
            );
        }
        out
    }

    pub fn quit(&self, ctx: &Ctx) -> Vec<Effect> {
        if ctx.folders_enabled {
            vec![Effect::RestoreFolder]
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{DesktopDir, Space};

    fn ctx() -> Ctx {
        Ctx {
            home: PathBuf::from(r"C:\Users\u"),
            original: PathBuf::from(r"C:\Users\u\Desktop"),
            folders_enabled: true,
        }
    }

    fn app(exe: &str) -> App {
        App {
            run: exe.to_lowercase(),
            args: None,
            cwd: None,
            exe: exe.into(),
        }
    }

    fn cfg(n: usize) -> Config {
        Config {
            spaces: (1..=n)
                .map(|i| Space {
                    name: format!("S{i}"),
                    wallpaper: None,
                    desktop: DesktopDir::Auto,
                    desklet: None,
                    apps: Vec::new(),
                })
                .collect(),
            ..Config::default()
        }
    }

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    const NONE: &dyn Fn(u32, &str) -> bool = &|_, _| false;
    const ALL: &dyn Fn(u32, &str) -> bool = &|_, _| true;

    #[test]
    fn setup_creates_missing_desktops() {
        let s = setup(&cfg(3), 1, &names(&[""]));
        assert_eq!(s.first(), Some(&Setup::Create(2)));
    }

    #[test]
    fn setup_never_removes_desktops() {
        let s = setup(&cfg(2), 5, &names(&["", "", "", "", ""]));
        assert!(!s.iter().any(|x| matches!(x, Setup::Create(_))));
        assert!(
            !s.iter()
                .any(|x| matches!(x, Setup::Rename { index, .. } if *index >= 2))
        );
    }

    #[test]
    fn setup_renames_only_default_names() {
        let s = setup(&cfg(3), 3, &names(&["", "Masaüstü 2", "Benim"]));
        let renamed: Vec<u32> = s
            .iter()
            .filter_map(|x| match x {
                Setup::Rename { index, .. } => Some(*index),
                _ => None,
            })
            .collect();
        assert_eq!(renamed, vec![0, 1]);
        assert!(s.contains(&Setup::Rename {
            index: 1,
            name: "S2".into()
        }));
    }

    #[test]
    fn setup_renames_new_desktops_too() {
        let s = setup(&cfg(2), 1, &names(&["Desktop 1"]));
        assert!(s.contains(&Setup::Rename {
            index: 1,
            name: "S2".into()
        }));
    }

    #[test]
    fn default_name_rule() {
        assert!(is_default_name("", 4));
        assert!(is_default_name("Desktop 3", 2));
        assert!(is_default_name("Masaüstü 3", 2));
        assert!(!is_default_name("Masaüstü 3", 1));
        assert!(!is_default_name("Kod", 0));
        assert!(!is_default_name("Benim Alan 1", 0));
    }

    #[test]
    fn wallpaper_is_set_on_each_switch_when_given() {
        let mut c = cfg(2);
        c.spaces[1].wallpaper = Some(PathBuf::from(r"C:\wp\b.jpg"));
        assert_eq!(setup(&c, 2, &names(&["S1", "S2"])), vec![]);
        let mut sw = Switcher::default();
        let wp = Effect::Wallpaper(PathBuf::from(r"C:\wp\b.jpg"));
        assert!(sw.changed(&c, &ctx(), 1, NONE).contains(&wp));
        assert!(sw.changed(&c, &ctx(), 1, NONE).contains(&wp));
        assert!(sw.startup(&c, &ctx(), 1, NONE).contains(&wp));
        let none = sw.changed(&c, &ctx(), 0, NONE);
        assert!(!none.iter().any(|x| matches!(x, Effect::Wallpaper(_))));
    }

    #[test]
    fn first_visit_launches_missing_apps() {
        let mut c = cfg(2);
        c.spaces[1].apps = vec![app("Code.exe")];
        let mut sw = Switcher::default();
        let e = sw.changed(&c, &ctx(), 1, NONE);
        assert!(e.contains(&Effect::Launch(app("Code.exe"))));
        let e = sw.changed(&c, &ctx(), 1, NONE);
        assert!(!e.iter().any(|x| matches!(x, Effect::Launch(_))));
    }

    #[test]
    fn always_launches_each_visit_if_missing() {
        let mut c = cfg(2);
        c.spaces[1].apps = vec![app("Code.exe")];
        c.launch = Launch::Always;
        let mut sw = Switcher::default();
        sw.changed(&c, &ctx(), 1, NONE);
        let e = sw.changed(&c, &ctx(), 1, NONE);
        assert!(e.contains(&Effect::Launch(app("Code.exe"))));
    }

    #[test]
    fn running_app_is_not_launched() {
        let mut c = cfg(2);
        c.spaces[1].apps = vec![app("Code.exe")];
        let e = Switcher::default().changed(&c, &ctx(), 1, ALL);
        assert!(!e.iter().any(|x| matches!(x, Effect::Launch(_))));
    }

    #[test]
    fn has_window_gets_index_and_exe() {
        let mut c = cfg(2);
        c.spaces[1].apps = vec![app("Code.exe"), app("wt.exe")];
        let only_code_on_1: &dyn Fn(u32, &str) -> bool = &|i, exe| i == 1 && exe == "Code.exe";
        let e = Switcher::default().changed(&c, &ctx(), 1, only_code_on_1);
        assert!(e.contains(&Effect::Launch(app("wt.exe"))));
        assert!(!e.contains(&Effect::Launch(app("Code.exe"))));
    }

    #[test]
    fn extra_desktop_has_no_effects() {
        assert_eq!(
            Switcher::default().changed(&cfg(3), &ctx(), 4, NONE),
            vec![]
        );
        assert_eq!(
            Switcher::default().startup(&cfg(3), &ctx(), 3, NONE),
            vec![]
        );
    }

    #[test]
    fn folders_disabled_skips_folder_effect() {
        let mut x = ctx();
        x.folders_enabled = false;
        let e = Switcher::default().changed(&cfg(2), &x, 1, NONE);
        assert!(!e.iter().any(|x| matches!(x, Effect::SetFolder(_))));
        assert_eq!(Switcher::default().quit(&x), vec![]);
    }

    #[test]
    fn effects_in_order() {
        let mut c = cfg(2);
        c.spaces[1].desklet = Some("kod".into());
        c.spaces[1].apps = vec![app("Code.exe")];
        c.spaces[1].wallpaper = Some(PathBuf::from(r"C:\wp\b.jpg"));
        let e = Switcher::default().changed(&c, &ctx(), 1, NONE);
        assert_eq!(
            e,
            vec![
                Effect::Wallpaper(PathBuf::from(r"C:\wp\b.jpg")),
                Effect::SetFolder(PathBuf::from(r"C:\Users\u\Spaces\S2\Desktop")),
                Effect::DeskletLayout("kod".into()),
                Effect::Launch(app("Code.exe")),
                Effect::Osd {
                    index: 1,
                    name: "S2".into()
                },
            ]
        );
    }

    #[test]
    fn startup_after_crash_reapplies_current_space() {
        let e = Switcher::default().startup(&cfg(3), &ctx(), 2, NONE);
        assert!(e.contains(&Effect::SetFolder(PathBuf::from(
            r"C:\Users\u\Spaces\S3\Desktop"
        ))));
        assert!(!e.iter().any(|x| matches!(x, Effect::Osd { .. })));
    }

    #[test]
    fn startup_counts_as_first_visit() {
        let mut c = cfg(1);
        c.spaces[0].apps = vec![app("Code.exe")];
        let mut sw = Switcher::default();
        assert!(
            sw.startup(&c, &ctx(), 0, NONE)
                .contains(&Effect::Launch(app("Code.exe")))
        );
        assert!(
            !sw.changed(&c, &ctx(), 0, NONE)
                .contains(&Effect::Launch(app("Code.exe")))
        );
    }

    #[test]
    fn quit_restores_folder() {
        assert_eq!(
            Switcher::default().quit(&ctx()),
            vec![Effect::RestoreFolder]
        );
    }
}
