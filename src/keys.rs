use std::collections::BTreeMap;

pub const CTRL: u8 = 1;
pub const ALT: u8 = 2;
pub const SHIFT: u8 = 4;
pub const WIN: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Chord {
    pub mods: u8,
    pub vk: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Space(u8),
    Move(u8),
    Pause,
    Reload,
}

fn key_code(name: &str) -> Option<u16> {
    let named = match name {
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "space" => 0x20,
        "enter" => 0x0D,
        "escape" => 0x1B,
        "tab" => 0x09,
        "backspace" => 0x08,
        _ => 0,
    };
    if named != 0 {
        return Some(named);
    }
    if let [c] = name.as_bytes()
        && c.is_ascii_alphanumeric()
    {
        return Some(c.to_ascii_uppercase() as u16);
    }
    let n: u16 = name.strip_prefix('f')?.parse().ok()?;
    (1..=24).contains(&n).then_some(0x70 + n - 1)
}

pub fn parse_chord(s: &str) -> Result<Chord, String> {
    let lower = s.to_ascii_lowercase();
    let mut parts: Vec<&str> = lower.split('+').map(str::trim).collect();
    let key = parts.pop().unwrap_or_default();
    let mut mods = 0;
    for m in parts {
        mods |= match m {
            "win" => WIN,
            "ctrl" => CTRL,
            "alt" => ALT,
            "shift" => SHIFT,
            _ => {
                return Err(format!(
                    "\"{s}\": unknown modifier \"{m}\" (use win, ctrl, alt, shift)"
                ));
            }
        };
    }
    if mods == 0 {
        return Err(format!(
            "\"{s}\": a shortcut needs at least one of win, ctrl, alt, shift"
        ));
    }
    let vk = key_code(key).ok_or_else(|| format!("\"{s}\": unknown key \"{key}\""))?;
    Ok(Chord { mods, vk })
}

fn parse_action(s: &str) -> Result<Option<Action>, String> {
    let lower = s.to_ascii_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    let n = |w: &str| match w.parse::<u8>() {
        Ok(n @ 1..=9) => Ok(n),
        _ => Err(format!("\"{s}\": space number must be 1 to 9")),
    };
    let action = match words.as_slice() {
        ["none"] => return Ok(None),
        ["space", w] => Action::Space(n(w)?),
        ["move", w] => Action::Move(n(w)?),
        ["pause"] => Action::Pause,
        ["reload"] => Action::Reload,
        _ => return Err(format!("\"{s}\": unknown action")),
    };
    Ok(Some(action))
}

pub fn parse_binding(chord: &str, action: &str) -> Result<Option<(Chord, Action)>, String> {
    let chord = parse_chord(chord)?;
    Ok(parse_action(action)?.map(|a| (chord, a)))
}

pub fn default_keys() -> BTreeMap<String, String> {
    let mut k = BTreeMap::new();
    for n in 1..=9 {
        k.insert(format!("win+{n}"), format!("space {n}"));
        k.insert(format!("win+shift+{n}"), format!("move {n}"));
    }
    k.insert("win+alt+s".into(), "pause".into());
    k
}

/// Shortcuts Windows or the other aea tools own; Spaces refuses to take them.
fn protected() -> Vec<Chord> {
    let mut list: Vec<String> = [
        "win+ctrl+left",
        "win+ctrl+right",
        "win+f",
        "win+shift+c",
        "win+shift+d",
        "ctrl+shift+v",
        "win+alt+v",
        "win+alt+d",
        // Tile
        "win+alt+left",
        "win+alt+right",
        "win+alt+up",
        "win+alt+down",
        "win+alt+space",
        "win+alt+p",
        "win+alt+t",
        "win+alt+escape",
        "win+alt+r",
        "win+alt+g",
        "win+alt+b",
        "win+alt+k",
    ]
    .map(String::from)
    .to_vec();
    list.extend((1..=9).map(|n| format!("win+alt+{n}")));
    list.iter().filter_map(|s| parse_chord(s).ok()).collect()
}

/// Bindings ready for the hook, plus errors for bad, duplicate and protected bindings,
/// which are left out.
pub fn keymap(keys: &BTreeMap<String, String>) -> (Vec<(Chord, Action)>, Vec<String>) {
    let protected = protected();
    let mut map: Vec<(Chord, Action)> = Vec::new();
    let mut errors = Vec::new();
    for (chord, action) in keys {
        match parse_binding(chord, action) {
            Ok(Some((c, a))) => {
                if protected.contains(&c) {
                    errors.push(format!(
                        "\"{chord}\" belongs to Windows or another aea tool"
                    ));
                } else if map.iter().any(|(m, _)| *m == c) {
                    errors.push(format!("\"{chord}\" is bound more than once"));
                } else {
                    map.push((c, a));
                }
            }
            Ok(None) => {}
            Err(e) => errors.push(e),
        }
    }
    (map, errors)
}

/// The hook's decision: a chord for a space that is not configured goes to Windows.
pub fn lookup(map: &[(Chord, Action)], chord: Chord, paused: bool, spaces: u8) -> Option<Action> {
    map.iter()
        .find(|(c, _)| *c == chord)
        .map(|(_, a)| *a)
        .filter(|a| !paused || *a == Action::Pause)
        .filter(|a| match a {
            Action::Space(n) | Action::Move(n) => *n <= spaces,
            _ => true,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> Chord {
        parse_chord(s).unwrap()
    }

    fn one(chord: &str, action: &str) -> (Vec<(Chord, Action)>, Vec<String>) {
        keymap(&BTreeMap::from([(chord.to_string(), action.to_string())]))
    }

    #[test]
    fn default_keys_cover_nine_spaces() {
        let (map, errors) = keymap(&default_keys());
        assert_eq!(map.len(), 19);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(map.contains(&(c("win+9"), Action::Space(9))));
        assert!(map.contains(&(c("win+shift+1"), Action::Move(1))));
        assert!(map.contains(&(c("win+alt+s"), Action::Pause)));
    }

    #[test]
    fn unconfigured_space_passes_through() {
        let (map, _) = keymap(&default_keys());
        assert_eq!(lookup(&map, c("win+4"), false, 3), None);
        assert_eq!(lookup(&map, c("win+shift+4"), false, 3), None);
        assert_eq!(lookup(&map, c("win+3"), false, 3), Some(Action::Space(3)));
        assert_eq!(
            lookup(&map, c("win+shift+3"), false, 3),
            Some(Action::Move(3))
        );
    }

    #[test]
    fn paused_only_allows_pause() {
        let (map, _) = keymap(&default_keys());
        assert_eq!(lookup(&map, c("win+1"), true, 3), None);
        assert_eq!(lookup(&map, c("win+alt+s"), true, 3), Some(Action::Pause));
    }

    #[test]
    fn protected_chord_is_rejected() {
        let (map, errors) = one("win+f", "space 1");
        assert!(map.is_empty());
        assert_eq!(errors.len(), 1);
        let (map, errors) = one("win+alt+v", "pause");
        assert!(map.is_empty() && errors.len() == 1);
    }

    #[test]
    fn none_disables_binding() {
        let mut keys = default_keys();
        keys.insert("win+1".into(), "none".into());
        let (map, errors) = keymap(&keys);
        assert!(errors.is_empty());
        assert_eq!(map.len(), 18);
        assert_eq!(lookup(&map, c("win+1"), false, 9), None);
    }

    #[test]
    fn space_out_of_range_is_error() {
        for action in [
            "space 0", "space 10", "move 0", "move 10", "space x", "jump 1",
        ] {
            let (map, errors) = one("win+1", action);
            assert!(map.is_empty() && errors.len() == 1, "{action}");
        }
        assert_eq!(
            parse_binding("win+1", "reload"),
            Ok(Some((c("win+1"), Action::Reload)))
        );
    }

    #[test]
    fn chord_needs_a_modifier_and_known_key() {
        assert!(parse_chord("1").is_err());
        assert!(parse_chord("hyper+1").is_err());
        assert!(parse_chord("win+nokey").is_err());
        assert_eq!(
            c("Win+Shift+2"),
            Chord {
                mods: WIN | SHIFT,
                vk: 0x32
            }
        );
    }
}
