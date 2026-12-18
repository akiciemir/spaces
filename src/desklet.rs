//! Tells Desklet which named layout to show, through `%APPDATA%\Desklet\active_layout`.

use std::io;
use std::path::Path;

/// Desklet's layout name rule: 1 to 64 of `A-Z a-z 0-9 _ -`.
pub fn valid_layout_name(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Does nothing when Desklet is not installed (no `appdata\Desklet`).
pub fn request_layout(appdata: &Path, name: &str) -> io::Result<()> {
    if !valid_layout_name(name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Desklet layout name \"{name}\" must be 1 to 64 of A-Z a-z 0-9 _ -"),
        ));
    }
    let dir = appdata.join("Desklet");
    if !dir.is_dir() {
        return Ok(());
    }
    // Desklet watches this folder; a rename makes the new name appear in one step.
    let tmp = dir.join("active_layout.tmp");
    std::fs::write(&tmp, name)?;
    std::fs::rename(&tmp, dir.join("active_layout"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("spaces-desklet-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn writes_active_layout_atomically() {
        let d = temp("write");
        std::fs::create_dir(d.join("Desklet")).unwrap();
        request_layout(&d, "kod").unwrap();
        request_layout(&d, "genel-2").unwrap();
        let file = d.join("Desklet").join("active_layout");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "genel-2");
        // No temporary file is left behind.
        assert_eq!(std::fs::read_dir(d.join("Desklet")).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn no_desklet_dir_is_noop() {
        let d = temp("none");
        request_layout(&d, "kod").unwrap();
        assert!(!d.join("Desklet").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn invalid_name_is_error() {
        let d = temp("invalid");
        std::fs::create_dir(d.join("Desklet")).unwrap();
        for bad in ["../x", "", "a b", "kod.toml", &"x".repeat(65)] {
            assert!(request_layout(&d, bad).is_err(), "{bad}");
        }
        assert!(!d.join("Desklet").join("active_layout").exists());
        assert!(valid_layout_name(&"x".repeat(64)) && valid_layout_name("A_z-9"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
