#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Hex,
    Rgb,
    Hsl,
}

impl Format {
    pub const ALL: [Self; 3] = [Self::Hex, Self::Rgb, Self::Hsl];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    General,
    Shortcut,
    Sounds,
}

impl Section {
    pub const ALL: [Self; 3] = [Self::General, Self::Shortcut, Self::Sounds];
    pub fn offset(self, step: i32) -> Self {
        Self::ALL[(self as i32 + step).rem_euclid(3) as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flash {
    None,
    Copied(Format),
    AutoCopied,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Idle,
    DragWindow,
    CloseButton,
    Minimize,
    ToggleTheme,
    ToggleSound,
    OpenSettings,
    PickColor,
    CopyColor(Format),
    Value(Format),
    ClearHistory,
    Swatch(usize),
    OpenWebsite,
    CloseSettings,
    Tab(Section),
    KeepRunning,
    QuitOnClose,
    ToggleStartup,
    ToggleAutoCopy,
    LightTheme,
    DarkTheme,
    ResetKey,
    Modifier(usize),
    Letter(usize),
    SaveKey,
    SoundSwitch,
    VolumeSlider,
    Preview(usize),
    SettingsLink,
    Speaker,
    CheckUpdate,
    CloseMain,
    RestoreMain,
    QuitApp,
}

use Action::*;
pub fn resolve(control: Action, settings: bool, background: bool) -> Action {
    match control {
        SettingsLink => OpenSettings,
        Speaker => SoundSwitch,
        Value(format) => CopyColor(format),

        CloseButton if settings => CloseSettings,
        CloseButton | CloseMain if !background => QuitApp,
        CloseButton => CloseMain,
        other => other,
    }
}

#[test]
fn close_respects_window_and_background_preference() {
    assert_eq!(resolve(CloseButton, true, false), CloseSettings);
    assert_eq!(resolve(CloseButton, false, true), CloseMain);
    assert_eq!(resolve(CloseMain, false, false), QuitApp);
}
