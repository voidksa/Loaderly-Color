use super::*;
pub fn apply(model: &mut ui::Ui, hwnd: HWND, binding: &mut i32, action: Action, x: i32) {
    match action {
        ToggleTheme | LightTheme | DarkTheme => {
            model.cfg.dark = if action == ToggleTheme {
                !model.cfg.dark
            } else {
                action == DarkTheme
            };
            desktop::DARK.set(model.cfg.dark);
            model.cfg.sound(Cue::Clack, 0.65)
        }
        ToggleSound | SoundSwitch => {
            model.cfg.mute = !model.cfg.mute;
            model.cfg.sound(Cue::Glint, 0.8)
        }
        KeepRunning | QuitOnClose => {
            model.cfg.background = action == KeepRunning;
            model.cfg.sound(Cue::Clack, 0.7)
        }
        ToggleStartup => {
            model.note.clear();
            if login::set(!model.startup).is_err() {
                model.note = "Startup error".into();
                model.cfg.sound(Cue::Deny, 0.5)
            } else {
                model.cfg.sound(Cue::Clack, 0.7)
            }
            model.startup = login::enabled()
        }
        ToggleAutoCopy => {
            model.cfg.auto = !model.cfg.auto;
            if !model.cfg.auto {
                model.cfg.sound(Cue::Off, 0.8)
            } else {
                model.cfg.sound(Cue::Clack, 0.7)
            }
        }
        ResetKey | Modifier(_) | Letter(_) => {
            model.note.clear();
            match action {
                ResetKey => {
                    model.mods = 5;
                    model.letter = 'C'
                }
                Modifier(index) => model.mods ^= 1 << index,
                Letter(index) => {
                    if let Some(key) = ui::LETTERS.chars().nth(index) {
                        model.letter = key;
                    }
                }
                _ => return,
            }
            model.cfg.sound(
                if matches!(action, Letter(_)) {
                    Cue::Glint
                } else {
                    Cue::Press
                },
                if matches!(action, Letter(_)) {
                    0.52
                } else {
                    1.0
                },
            )
        }
        SaveKey => {
            let shortcut = model.combo();
            if model.can_save() && hotkey::bind(hwnd, binding, &mut model.key, &shortcut) {
                model.cfg.hotkey = shortcut;
                model.note = "Saved".into();
                model.cfg.sound(Cue::Paid, 0.7)
            } else {
                model.note = "Unavailable".into();
                model.cfg.sound(Cue::Deny, 0.5)
            }
        }
        VolumeSlider => model.cfg.volume = layout::volume_at(x),
        Preview(index) => model
            .cfg
            .sound([Cue::Landed, Cue::BubbleTap, Cue::Paid][index], 0.85),
        _ => {}
    }
}
