use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub language: Language,
    pub spaces: Vec<Space>,
    pub launch: Launch,
    pub follow: bool,
    pub osd: Osd,
    pub keys: BTreeMap<String, String>,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Auto,
    En,
    Tr,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Space {
    pub name: String,
    #[serde(default)]
    pub wallpaper: Option<PathBuf>,
    #[serde(default)]
    pub desktop: DesktopDir,
    #[serde(default)]
    pub desklet: Option<String>,
    #[serde(default)]
    pub apps: Vec<App>,
}

/// `"default"`: the user's own Desktop folder, `"auto"`: `%USERPROFILE%\Spaces\<name>\Desktop`,
/// anything else: an absolute path.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(try_from = "String", into = "String")]
pub enum DesktopDir {
    #[default]
    Default,
    Auto,
    Path(PathBuf),
}

impl TryFrom<String> for DesktopDir {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.to_ascii_lowercase().as_str() {
            "default" => Ok(DesktopDir::Default),
            "auto" => Ok(DesktopDir::Auto),
            _ if Path::new(&s).is_absolute() => Ok(DesktopDir::Path(PathBuf::from(s))),
            _ => Err(format!(
                "desktop \"{s}\" must be \"default\", \"auto\" or an absolute path"
            )),
        }
    }
}

impl From<DesktopDir> for String {
    fn from(d: DesktopDir) -> String {
        match d {
            DesktopDir::Default => "default".into(),
            DesktopDir::Auto => "auto".into(),
            DesktopDir::Path(p) => p.to_string_lossy().into_owned(),
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct App {
    pub run: String,
    #[serde(default)]
    pub args: Option<String>,
    #[serde(default)]
    pub cwd: Option<PathBuf>,
    #[serde(rename = "match")]
    pub exe: String,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Launch {
    #[default]
    First,
    Always,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Osd {
    pub enabled: bool,
    pub duration_ms: u32,
    pub anim_ms: u32,
    pub font: String,
    pub size: u32,
    pub background: Color,
    pub foreground: Color,
    pub corner: u32,
}

impl Default for Osd {
    fn default() -> Self {
        Osd {
            enabled: true,
            duration_ms: 600,
            anim_ms: 200,
            font: "Segoe UI Variable".into(),
            size: 28,
            background: Color(0x1f, 0x1f, 0x1f, 0xe6),
            foreground: Color(0xff, 0xff, 0xff, 0xff),
            corner: 12,
        }
    }
}

/// `"#RRGGBB"` or `"#RRGGBBAA"`.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(try_from = "String", into = "String")]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        let bad = || format!("invalid color \"{s}\": use \"#RRGGBB\" or \"#RRGGBBAA\"");
        let hex = s
            .strip_prefix('#')
            .filter(|h| (h.len() == 6 || h.len() == 8) && h.is_ascii())
            .ok_or_else(bad)?;
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| bad());
        let a = if hex.len() == 8 { byte(6)? } else { 0xff };
        Ok(Color(byte(0)?, byte(2)?, byte(4)?, a))
    }
}

impl From<Color> for String {
    fn from(Color(r, g, b, a): Color) -> String {
        if a == 0xff {
            format!("#{r:02x}{g:02x}{b:02x}")
        } else {
            format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        let space = |name: &str, desktop| Space {
            name: name.into(),
            wallpaper: None,
            desktop,
            desklet: None,
            apps: Vec::new(),
        };
        Config {
            language: Language::Auto,
            spaces: vec![
                space("1", DesktopDir::Default),
                space("2", DesktopDir::Auto),
                space("3", DesktopDir::Auto),
            ],
            launch: Launch::First,
            follow: true,
            osd: Osd::default(),
            keys: crate::keys::default_keys(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfigError {
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub message: String,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.line, self.column) {
            (Some(l), Some(c)) => write!(f, "line {l}, column {c}: {}", self.message),
            _ => f.write_str(&self.message),
        }
    }
}

pub fn parse(text: &str) -> Result<Config, ConfigError> {
    // Editors such as PowerShell 5 save UTF-8 with a byte order mark.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let config: Config = serde_json::from_str(text).map_err(|e| ConfigError {
        line: Some(e.line()),
        column: Some(e.column()),
        // serde_json appends " at line L column C"; Display already leads with the position.
        message: e
            .to_string()
            .rsplit_once(" at line ")
            .map_or_else(|| e.to_string(), |(m, _)| m.to_string()),
    })?;
    validate(&config).map_err(|message| ConfigError {
        line: None,
        column: None,
        message,
    })?;
    Ok(config)
}

pub fn default_json() -> String {
    serde_json::to_string_pretty(&Config::default()).expect("default config serializes")
}

pub fn config_dir() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").unwrap_or_else(|| ".".into());
    PathBuf::from(home)
        .join(".config")
        .join("aea")
        .join(".spaces")
}

pub fn load_or_create(path: &Path) -> Result<Config, ConfigError> {
    let io = |e: std::io::Error| ConfigError {
        line: None,
        column: None,
        message: format!("{}: {e}", path.display()),
    };
    if !path.exists() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        std::fs::write(path, default_json()).map_err(io)?;
        return Ok(Config::default());
    }
    parse(&std::fs::read_to_string(path).map_err(io)?)
}

fn validate(c: &Config) -> Result<(), String> {
    if c.spaces.is_empty() || c.spaces.len() > 9 {
        return Err(format!(
            "spaces has {} entries, must have 1 to 9",
            c.spaces.len()
        ));
    }
    let mut names: Vec<String> = Vec::new();
    let mut folders: Vec<String> = Vec::new();
    for (i, s) in c.spaces.iter().enumerate() {
        let at = format!("spaces[{i}]");
        let name = s.name.trim();
        if name.is_empty() {
            return Err(format!("{at}.name is empty"));
        }
        let key = name.to_lowercase();
        if names.contains(&key) {
            return Err(format!("{at}.name \"{name}\" is used twice"));
        }
        names.push(key);
        if s.desktop == DesktopDir::Auto {
            // Windows paths ignore case, so "Kod" and "kod" would share a folder.
            let folder = sanitize(&s.name).to_lowercase();
            if folders.contains(&folder) {
                return Err(format!(
                    "{at}.name \"{name}\" gives the same Spaces folder as another \"auto\" space"
                ));
            }
            folders.push(folder);
        }
        if let Some(d) = &s.desklet
            && !crate::desklet::valid_layout_name(d)
        {
            return Err(format!(
                "{at}.desklet \"{d}\" must be 1 to 64 of A-Z a-z 0-9 _ -"
            ));
        }
        if let Some(w) = &s.wallpaper
            && !w.is_absolute()
        {
            return Err(format!("{at}.wallpaper must be an absolute path"));
        }
        for (j, a) in s.apps.iter().enumerate() {
            if a.run.trim().is_empty() || a.exe.trim().is_empty() {
                return Err(format!("{at}.apps[{j}] needs \"run\" and \"match\""));
            }
        }
    }
    let o = &c.osd;
    if o.duration_ms == 0 || o.duration_ms > 10_000 {
        return Err(format!(
            "osd.duration_ms is {}, must be between 1 and 10000",
            o.duration_ms
        ));
    }
    if o.anim_ms.saturating_mul(2) > o.duration_ms {
        return Err(format!(
            "osd.anim_ms is {}: fading in and out must fit in osd.duration_ms ({})",
            o.anim_ms, o.duration_ms
        ));
    }
    if o.size < 6 || o.size > 200 {
        return Err(format!("osd.size is {}, must be between 6 and 200", o.size));
    }
    if o.corner > 100 {
        return Err(format!(
            "osd.corner is {}, must be between 0 and 100",
            o.corner
        ));
    }
    Ok(())
}

/// A space name as a Windows folder name: invalid characters become `_`, trailing dots and
/// spaces go, and reserved device names get a leading `_`.
pub fn sanitize(name: &str) -> String {
    let s: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let s = s.trim_end_matches(['.', ' ']);
    let stem = s.split('.').next().unwrap_or_default().to_ascii_uppercase();
    let b = stem.as_bytes();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (b.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && (b'1'..=b'9').contains(&b[3]));
    match (s.is_empty(), reserved) {
        (true, _) => "_".into(),
        (false, true) => format!("_{s}"),
        (false, false) => s.into(),
    }
}

pub fn space_folder(space: &Space, home: &Path, original: &Path) -> PathBuf {
    match &space.desktop {
        DesktopDir::Default => original.to_path_buf(),
        DesktopDir::Auto => home
            .join("Spaces")
            .join(sanitize(&space.name))
            .join("Desktop"),
        DesktopDir::Path(p) => p.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_spaces(spaces: &str) -> String {
        format!(r#"{{ "spaces": {spaces} }}"#)
    }

    #[test]
    fn default_json_roundtrips() {
        let cfg = parse(&default_json()).unwrap();
        assert_eq!(cfg, Config::default());
        assert_eq!(cfg.spaces.len(), 3);
        assert_eq!(cfg.spaces[0].desktop, DesktopDir::Default);
        assert_eq!(cfg.spaces[1].desktop, DesktopDir::Auto);
        assert_eq!(cfg.osd.background, Color(0x1f, 0x1f, 0x1f, 0xe6));
    }

    #[test]
    fn rejects_zero_or_more_than_nine_spaces() {
        assert!(parse(&with_spaces("[]")).is_err());
        let ten: Vec<String> = (1..=10).map(|n| format!(r#"{{"name":"s{n}"}}"#)).collect();
        assert!(parse(&with_spaces(&format!("[{}]", ten.join(",")))).is_err());
        let nine = &ten[..9];
        assert!(parse(&with_spaces(&format!("[{}]", nine.join(",")))).is_ok());
    }

    #[test]
    fn rejects_duplicate_or_empty_names() {
        assert!(parse(&with_spaces(r#"[{"name":"a"},{"name":"A"}]"#)).is_err());
        assert!(parse(&with_spaces(r#"[{"name":"  "}]"#)).is_err());
        assert!(parse(&with_spaces(r#"[{"name":""}]"#)).is_err());
    }

    #[test]
    fn rejects_relative_desktop_path() {
        let e = parse(&with_spaces(r#"[{"name":"a","desktop":"Masaustu"}]"#)).unwrap_err();
        assert!(e.message.contains("absolute"), "{e}");
        let ok = parse(&with_spaces(r#"[{"name":"a","desktop":"D:\\Work\\Desk"}]"#)).unwrap();
        assert_eq!(
            ok.spaces[0].desktop,
            DesktopDir::Path(PathBuf::from(r"D:\Work\Desk"))
        );
    }

    #[test]
    fn auto_folder_name_is_sanitized() {
        assert_eq!(sanitize("Kod/Web"), "Kod_Web");
        assert_eq!(sanitize("a:b"), "a_b");
        assert_eq!(sanitize("son. "), "son");
        assert_eq!(sanitize("CON"), "_CON");
        assert_eq!(sanitize("com1"), "_com1");
        assert_eq!(sanitize("Yazılım"), "Yazılım");
        assert!(parse(&with_spaces(r#"[{"name":""}]"#)).is_err());
    }

    #[test]
    fn auto_folders_must_be_unique() {
        let two = r#"[{"name":"a/b","desktop":"auto"},{"name":"a:b","desktop":"auto"}]"#;
        assert!(parse(&with_spaces(two)).is_err());
        // Only auto spaces share the Spaces folder.
        let mixed = r#"[{"name":"a/b","desktop":"auto"},{"name":"a:b"}]"#;
        assert!(parse(&with_spaces(mixed)).is_ok());
    }

    #[test]
    fn desklet_name_is_validated() {
        assert!(parse(&with_spaces(r#"[{"name":"a","desklet":"kod_2"}]"#)).is_ok());
        for bad in ["../x", "", "a b"] {
            let json = format!(r#"[{{"name":"a","desklet":"{bad}"}}]"#);
            assert!(parse(&with_spaces(&json)).is_err(), "{bad}");
        }
    }

    #[test]
    fn unknown_key_is_error() {
        assert!(parse(r#"{ "spacez": [] }"#).is_err());
        assert!(parse(&with_spaces(r#"[{"name":"a","wallpapr":"x"}]"#)).is_err());
    }

    #[test]
    fn osd_anim_must_fit_duration() {
        let cfg =
            |d: u32, a: u32| format!(r#"{{ "osd": {{ "duration_ms": {d}, "anim_ms": {a} }} }}"#);
        assert!(parse(&cfg(600, 301)).is_err());
        assert!(parse(&cfg(600, 300)).is_ok());
    }

    #[test]
    fn space_folder_by_kind() {
        let home = Path::new(r"C:\Users\u");
        let original = Path::new(r"C:\Users\u\Desktop");
        let mut s = Config::default().spaces[0].clone();
        assert_eq!(space_folder(&s, home, original), original);
        s.name = "Kod/Web".into();
        s.desktop = DesktopDir::Auto;
        assert_eq!(
            space_folder(&s, home, original),
            Path::new(r"C:\Users\u\Spaces\Kod_Web\Desktop")
        );
        s.desktop = DesktopDir::Path(PathBuf::from(r"D:\X"));
        assert_eq!(space_folder(&s, home, original), Path::new(r"D:\X"));
    }

    #[test]
    fn bom_and_bad_json_report_position() {
        assert!(parse(&format!("\u{feff}{}", default_json())).is_ok());
        let e = parse("{\n  \"follow\": 5\n}").unwrap_err();
        assert_eq!(e.line, Some(2));
    }

    #[test]
    fn load_or_create_writes_default() {
        let dir = std::env::temp_dir().join(format!("spaces-cfg-{}", std::process::id()));
        let path = dir.join("config.json");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load_or_create(&path).unwrap(), Config::default());
        assert!(path.exists());
        assert_eq!(load_or_create(&path).unwrap(), Config::default());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
