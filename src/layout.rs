use crate::controls::{Action, Action::*};
pub const WIDTH: i32 = 359;
pub const HEIGHT: i32 = 481;
pub const TRACK_LEFT: i32 = 57;
pub const TRACK_WIDTH: i32 = 282;
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Bounds {
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn contains(self, x: i32, y: i32) -> bool {
        (self.x..self.x + self.width).contains(&x) && (self.y..self.y + self.height).contains(&y)
    }

    pub fn center(self) -> (i32, i32) {
        (self.x + self.width / 2, self.y + self.height / 2)
    }
}

pub fn tab_bounds(index: f32) -> Bounds {
    Bounds::new(53 + (index * 86.) as i32, 60, 82, 36)
}

pub fn thumb(volume: u8) -> Bounds {
    Bounds::new(
        TRACK_LEFT - 8 + i32::from(volume) * TRACK_WIDTH / 100,
        263,
        16,
        16,
    )
}

pub fn volume_at(x: i32) -> u8 {
    ((x - TRACK_LEFT) * 100 / TRACK_WIDTH).clamp(0, 100) as u8
}

impl Action {
    pub fn bounds(self) -> Bounds {
        let rect = Bounds::new;
        let title = |x| rect(x - 14, 9, 28, 30);
        match self {
            CloseButton => title(336),
            Minimize => title(305),
            ToggleTheme => title(262),
            ToggleSound => title(230),
            OpenSettings => title(199),
            DragWindow => rect(0, 0, WIDTH, 49),
            PickColor => rect(20, 206, 319, 36),
            CopyColor(format) => rect(267, 257 + format as i32 * 39, 72, 26),
            Value(format) => rect(60, 257 + format as i32 * 39, 202, 26),
            ClearHistory => rect(298, 373, 46, 25),
            Swatch(index) => rect(20 + 41 * index as i32, 401, 36, 29),
            OpenWebsite => rect(11, 452, 102, 25),
            SettingsLink => rect(198, 452, 150, 25),
            CheckUpdate => rect(12, 441, 227, 32),
            CloseSettings => rect(251, 441, 88, 32),
            Tab(section) => tab_bounds(section as u8 as f32),
            KeepRunning => rect(20, 165, 112, 24),
            QuitOnClose => rect(144, 165, 85, 24),
            ToggleStartup => rect(299, 223, 40, 24),
            ToggleAutoCopy => rect(299, 286, 40, 24),
            LightTheme => rect(20, 393, 60, 24),
            DarkTheme => rect(95, 393, 60, 24),
            ResetKey => rect(242, 134, 100, 27),
            Modifier(index) => rect(20 + 84 * index as i32, 170, 76, 34),
            Letter(index) => rect(
                20 + index as i32 % 9 * 36,
                214 + index as i32 / 9 * 37,
                30,
                31,
            ),
            SaveKey => rect(217, 366, 122, 32),
            SoundSwitch => rect(299, 131, 40, 24),
            VolumeSlider => rect(TRACK_LEFT, 260, TRACK_WIDTH, 22),
            Speaker => rect(20, 255, 30, 30),
            Preview(index) => rect(136 + index as i32 * 68, 379, 63, 32),
            Idle | CloseMain | RestoreMain | QuitApp => rect(0, 0, 0, 0),
        }
    }
}
