use super::*;

pub struct Ui {
    pub cfg: Config,
    pub hex: String,
    pub tab: Section,
    pub mods: i32,
    pub letter: char,
    pub key: String,
    pub note: String,
    pub startup: bool,
    pub flash: Flash,
    pub hover: Action,
    pub focus: Action,
    pub active: bool,
    pub slide: f32,
    pub update: update::Status,
}

pub const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
impl Ui {
    pub fn new(cfg: Config, key: String, startup: bool) -> Self {
        let mut model = Self {
            hex: cfg.palette()[0].clone(),
            cfg,
            key,
            tab: Section::General,
            mods: 0,
            letter: 'C',
            note: String::new(),
            startup,
            flash: Flash::None,
            hover: Idle,
            focus: Idle,
            active: false,
            slide: 0.,
            update: Status::Checking,
        };
        model.reset();
        model
    }

    pub fn reset(&mut self) {
        self.mods = 0;
        for (i, m) in ["Ctrl", "Alt", "Shift"].iter().enumerate() {
            if self.key.contains(m) {
                self.mods |= 1 << i
            }
        }
        self.letter = self.key.chars().last().unwrap_or('C');
        self.note.clear()
    }

    pub fn combo(&self) -> String {
        let mut shortcut = String::new();
        for (i, m) in ["Ctrl", "Alt", "Shift"].iter().enumerate() {
            if self.mods & (1 << i) != 0 {
                shortcut.push_str(m);
                shortcut.push('+')
            }
        }
        shortcut.push(self.letter);
        shortcut
    }

    pub fn can_save(&self) -> bool {
        self.mods & 3 != 0 && self.combo() != self.key
    }

    pub fn hit(&self, x: i32, y: i32) -> Action {
        if !layout::Bounds::new(0, 0, layout::WIDTH, layout::HEIGHT).contains(x, y) {
            return Idle;
        }
        if DragWindow.bounds().contains(x, y) {
            return [
                CloseButton,
                Minimize,
                ToggleTheme,
                ToggleSound,
                OpenSettings,
            ]
            .into_iter()
            .find(|&id| (!self.active || id == CloseButton) && id.bounds().contains(x, y))
            .unwrap_or(DragWindow);
        }
        if self.active
            && self.tab == Section::Sounds
            && layout::thumb(self.cfg.volume).contains(x, y)
        {
            return VolumeSlider;
        }

        let mut hit = Idle;
        self.visit_controls(|control| {
            if control.bounds().contains(x, y) {
                hit = control;
            }
        });
        hit
    }

    fn visit_controls(&self, mut visit: impl FnMut(Action)) {
        if !self.active {
            [
                OpenSettings,
                ToggleSound,
                ToggleTheme,
                Minimize,
                CloseButton,
                PickColor,
            ]
            .into_iter()
            .for_each(&mut visit);
            for format in Format::ALL {
                visit(CopyColor(format));
                visit(Value(format));
            }
            if !self.cfg.recent.is_empty() {
                visit(ClearHistory);
            }
            for index in 0..self.cfg.palette().len() {
                visit(Swatch(index));
            }
            visit(OpenWebsite);
            visit(SettingsLink);
            return;
        }
        visit(CloseButton);
        for section in Section::ALL {
            visit(Tab(section));
        }
        match self.tab {
            Section::General => [
                KeepRunning,
                QuitOnClose,
                ToggleStartup,
                ToggleAutoCopy,
                LightTheme,
                DarkTheme,
            ]
            .into_iter()
            .for_each(&mut visit),
            Section::Shortcut => {
                visit(ResetKey);
                for index in 0..3 {
                    visit(Modifier(index));
                }
                for index in 0..LETTERS.len() {
                    visit(Letter(index));
                }
                if self.can_save() {
                    visit(SaveKey);
                }
            }
            Section::Sounds => {
                visit(SoundSwitch);
                visit(VolumeSlider);
                visit(Speaker);
                for index in 0..3 {
                    visit(Preview(index));
                }
            }
        }
        visit(CheckUpdate);
        visit(CloseSettings);
    }

    pub fn stops(&self) -> Vec<Action> {
        let mut stops = Vec::new();
        self.visit_controls(|control| {
            if !matches!(control, Value(_) | Speaker | SettingsLink) {
                stops.push(control)
            }
        });
        stops
    }

    pub fn save(&mut self) {
        if self.cfg.save().is_err() {
            self.note = "Save failed".into();
        }
    }
}

#[test]
fn every_control_has_a_clickable_center() {
    let mut model = Ui::new(Config::default(), "Ctrl+Shift+C".into(), false);
    model.letter = 'Z';
    for active in [false, true] {
        model.active = active;
        for section in Section::ALL {
            model.tab = section;
            model.visit_controls(|control| {
                let (x, y) = control.bounds().center();
                assert_eq!(model.hit(x, y), control);
            });
        }
    }
}
