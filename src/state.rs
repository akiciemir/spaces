//! `state.json`: the user's own Desktop path and the folders Spaces last used.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct State {
    /// The Desktop path before Spaces first changed it. Written once, never replaced.
    pub original: PathBuf,
    /// (space name, folder) in config order, as last applied.
    pub folders: Vec<(String, PathBuf)>,
}

/// `None` when the file is missing or unreadable; a broken file is kept as `state.json.bad`.
pub fn load(path: &Path) -> Option<State> {
    let text = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str(&text) {
        Ok(s) => Some(s),
        Err(_) => {
            let mut bad = path.as_os_str().to_owned();
            bad.push(".bad");
            let _ = std::fs::rename(path, bad);
            None
        }
    }
}

/// Writes a temporary file and renames it over the old one, so a crash never leaves half a file.
pub fn save(path: &Path, s: &State) -> io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let json = serde_json::to_string_pretty(s).map_err(io::Error::other)?;
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)
}

fn lower(p: &Path) -> PathBuf {
    PathBuf::from(p.to_string_lossy().to_lowercase())
}

/// Whether `p` is `dir` or inside it, ignoring case like Windows does.
fn under(p: &Path, dir: &Path) -> bool {
    lower(p).starts_with(lower(dir))
}

/// The user's own Desktop path. A path inside `%USERPROFILE%\Spaces` is never taken as it:
/// it means Spaces changed the Desktop and lost its state, so the stock Desktop is used.
pub fn resolve_original(prev: Option<State>, current: &Path, home: &Path) -> PathBuf {
    let candidate = prev.map_or_else(|| current.to_path_buf(), |s| s.original);
    if under(&candidate, &home.join("Spaces")) {
        home.join("Desktop")
    } else {
        candidate
    }
}

/// (old, new) for each space, matched by position, whose folder changed. Touches no file.
pub fn renamed(prev: &State, now: &[(String, PathBuf)]) -> Vec<(PathBuf, PathBuf)> {
    prev.folders
        .iter()
        .zip(now)
        .filter(|((_, old), (_, new))| lower(old) != lower(new))
        .map(|((_, old), (_, new))| (old.clone(), new.clone()))
        .collect()
}

/// Whether the Desktop lives in OneDrive (Known Folder Move).
pub fn onedrive_redirected(original: &Path, onedrive: Option<&Path>) -> bool {
    onedrive.is_some_and(|od| under(original, od))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home() -> PathBuf {
        PathBuf::from(r"C:\Users\u")
    }

    fn state(original: &str) -> State {
        State {
            original: PathBuf::from(original),
            folders: Vec::new(),
        }
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("spaces-state-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn original_kept_from_previous_state() {
        let got = resolve_original(Some(state(r"D:\X")), Path::new(r"E:\Other"), &home());
        assert_eq!(got, Path::new(r"D:\X"));
    }

    #[test]
    fn original_never_recorded_from_space_folder() {
        let current = Path::new(r"C:\Users\u\Spaces\Kod\Desktop");
        assert_eq!(
            resolve_original(None, current, &home()),
            Path::new(r"C:\Users\u\Desktop")
        );
        // Windows paths ignore case.
        let current = Path::new(r"c:\users\U\spaces\Kod\Desktop");
        assert_eq!(
            resolve_original(None, current, &home()),
            Path::new(r"C:\Users\u\Desktop")
        );
        // A hand-edited state pointing into Spaces is not trusted either.
        let prev = state(r"C:\Users\u\Spaces\Kod\Desktop");
        assert_eq!(
            resolve_original(Some(prev), current, &home()),
            Path::new(r"C:\Users\u\Desktop")
        );
    }

    #[test]
    fn original_from_current_when_fresh() {
        let current = Path::new(r"D:\Masaüstü");
        assert_eq!(resolve_original(None, current, &home()), current);
        // A sibling folder whose name only starts with "Spaces" is not a Spaces folder.
        let current = Path::new(r"C:\Users\u\SpacesOld\Desktop");
        assert_eq!(resolve_original(None, current, &home()), current);
    }

    #[test]
    fn corrupt_state_is_moved_aside() {
        let d = temp("corrupt");
        let p = d.join("state.json");
        std::fs::write(&p, "{ not json").unwrap();
        assert_eq!(load(&p), None);
        assert!(!p.exists());
        assert!(d.join("state.json.bad").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn missing_state_is_none() {
        let d = temp("missing");
        assert_eq!(load(&d.join("state.json")), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn save_then_load_roundtrips() {
        let d = temp("save");
        let p = d.join("state.json");
        let s = State {
            original: PathBuf::from(r"C:\Users\ü\Desktop"),
            folders: vec![(
                "Kod".into(),
                PathBuf::from(r"C:\Users\ü\Spaces\Kod\Desktop"),
            )],
        };
        save(&p, &s).unwrap();
        save(&p, &s).unwrap();
        assert_eq!(load(&p), Some(s));
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn renamed_space_warns_and_keeps_old_folder() {
        let d = temp("renamed");
        let old = d.join(r"Spaces\Kod\Desktop");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("a.txt"), "x").unwrap();
        let prev = State {
            original: d.join("Desktop"),
            folders: vec![("Kod".into(), old.clone())],
        };
        let new = d.join(r"Spaces\Yazılım\Desktop");
        let now = vec![("Yazılım".to_string(), new.clone())];
        assert_eq!(renamed(&prev, &now), vec![(old.clone(), new.clone())]);
        assert!(old.join("a.txt").exists());
        assert!(!new.exists());
        // Same folder, different case: not a rename.
        let same = vec![(
            "kod".to_string(),
            PathBuf::from(old.to_string_lossy().to_uppercase()),
        )];
        assert_eq!(renamed(&prev, &same), vec![]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn onedrive_detection() {
        let od = Path::new(r"C:\Users\u\OneDrive");
        assert!(onedrive_redirected(
            Path::new(r"C:\Users\u\OneDrive\Desktop"),
            Some(od)
        ));
        assert!(onedrive_redirected(
            Path::new(r"c:\users\u\onedrive\Masaüstü"),
            Some(od)
        ));
        assert!(!onedrive_redirected(
            Path::new(r"C:\Users\u\Desktop"),
            Some(od)
        ));
        assert!(!onedrive_redirected(
            Path::new(r"C:\Users\u\OneDrive\Desktop"),
            None
        ));
    }
}
