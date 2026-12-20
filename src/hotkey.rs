use super::*;
const FIRST: i32 = 71;
const SECOND: i32 = 72;
pub fn owns(slot: usize) -> bool {
    slot == FIRST as usize || slot == SECOND as usize
}

fn parse(label: &str) -> Option<(u32, u32)> {
    let mut parts = label.rsplit('+');
    let key_bytes = parts.next()?.as_bytes();
    if key_bytes.len() != 1 || !(key_bytes[0].is_ascii_uppercase() || key_bytes[0].is_ascii_digit())
    {
        return None;
    }
    let mut modifiers = 0;
    for part in parts {
        let modifier = match part {
            "Ctrl" => MOD_CONTROL,
            "Alt" => MOD_ALT,
            "Shift" => MOD_SHIFT,
            _ => return None,
        };
        if modifiers & modifier != 0 {
            return None;
        }
        modifiers |= modifier;
    }
    if modifiers & (MOD_CONTROL | MOD_ALT) == 0 {
        return None;
    }
    Some((modifiers, key_bytes[0] as u32))
}

pub fn bind(hwnd: HWND, id: &mut i32, active: &mut String, label: &str) -> bool {
    if label.is_empty() {
        return false;
    }
    if label == active {
        return true;
    }
    let Some((modifiers, key)) = parse(label) else {
        return false;
    };
    let next = if *id == FIRST { SECOND } else { FIRST };
    unsafe {
        if RegisterHotKey(hwnd, next, modifiers | MOD_NOREPEAT, key) == 0 {
            return false;
        }
        if *id != 0 {
            UnregisterHotKey(hwnd, *id);
        }
    }
    *id = next;
    *active = label.into();
    true
}

#[test]
fn rejects_unmodified_or_malformed_shortcuts() {
    for value in [
        "",
        "Shift+C",
        "A",
        "Ctrl+AB",
        "Ctrl+",
        "Unknown+A",
        "Ctrl+Ctrl+C",
    ] {
        assert_eq!(parse(value), None);
    }
    assert_eq!(parse("Alt+1"), Some((MOD_ALT, 49)));
}

#[test]
fn failed_rebind_retains_active_shortcut() {
    unsafe {
        let mut id = 0;
        let mut key = String::new();

        let first = ('A'..='Z')
            .find(|ch| bind(nil(), &mut id, &mut key, &format!("Ctrl+Shift+{ch}")))
            .expect("no available test shortcut");
        let original = key.clone();
        assert!(('A'..='Z')
            .any(|ch| ch != first && bind(nil(), &mut id, &mut key, &format!("Ctrl+Shift+{ch}"))));
        let next = key.clone();
        assert_ne!(
            RegisterHotKey(nil(), 85, MOD_CONTROL | MOD_SHIFT, first as u32),
            0
        );
        assert!(!bind(nil(), &mut id, &mut key, &original));
        assert_eq!(key, next);
        UnregisterHotKey(nil(), id);
        UnregisterHotKey(nil(), 85);
        println!("Rebound {original} -> {next}; busy shortcut rejected; new binding retained");
    }
}
