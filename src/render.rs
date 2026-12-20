use super::*;
use ui::{Ui, LETTERS};

fn color(c: u32) -> u32 {
    c.swap_bytes() >> 8
}

struct Draw {
    dc: HDC,
    bg: u32,
    fg: u32,
    sub: u32,
    line: u32,
    ctrl: u32,
    sel: u32,
    accent: u32,
    inv: u32,
    top: u32,
    nav: u32,
    hover: Action,
    focus: Action,
}

impl Draw {
    fn rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
        unsafe {
            let rect = RECT {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            };
            let b = GetStockObject(DC_BRUSH);
            SetDCBrushColor(self.dc, color(c));
            if r == 0 {
                FillRect(self.dc, &rect, b);
            } else {
                SelectObject(self.dc, b);
                SelectObject(self.dc, GetStockObject(NULL_PEN));
                RoundRect(self.dc, x, y, x + w, y + h, r * 2, r * 2);
            }
        }
    }

    fn text(
        &self,
        (x, y, w): (i32, i32, i32),
        (size, weight): (i32, i32),
        c: u32,
        t: &str,
        align: u32,
    ) {
        unsafe {
            let f = CreateFontW(
                -size,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                4,
                0,
                typography::face(weight),
            );
            let old = SelectObject(self.dc, f);
            let a: Vec<u16> = t.encode_utf16().collect();
            SetTextColor(self.dc, color(c));
            DrawTextW(
                self.dc,
                a.as_ptr(),
                a.len() as _,
                &mut RECT {
                    left: x,
                    right: x + w,
                    top: y - 18,
                    bottom: y + 18,
                },
                DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | align,
            );
            SelectObject(self.dc, old);
            DeleteObject(f);
        }
    }

    fn label(&self, x: i32, y: i32, t: &str) {
        self.text((x, y, 338 - x), (13, 600), self.fg, t, 0)
    }

    fn small(&self, x: i32, y: i32, t: &str) {
        self.text((x, y, 339 - x), (12, 400), self.sub, t, 0)
    }

    fn glyph(&self, id: usize, x: i32, y: i32, c: u32, base: u32) {
        let a = include_bytes!("../assets/icons.bin");
        for j in 0..16 {
            for i in 0..16 {
                let mut v = 0;
                for dy in 0..3 {
                    for dx in 0..3 {
                        v += a[id * 2304 + (j * 3 + dy) * 48 + i * 3 + dx] as u32;
                    }
                }
                if v > 0 {
                    let mut z = 0;
                    for sh in [0, 8, 16] {
                        z |= ((((c >> sh) & 255) * v + ((base >> sh) & 255) * (2295 - v)) / 2295)
                            << sh;
                    }
                    self.rect(x + i as i32 - 8, y + j as i32 - 8, 1, 1, 0, z);
                }
            }
        }
    }

    fn pad(&self, id: Action, c: u32) -> u32 {
        let layout::Bounds {
            x,
            y,
            width: w,
            height: h,
        } = id.bounds();
        let bg = if self.hover == id { self.sel } else { c };
        self.rect(x, y, w, h, 6, bg);
        if self.focus == id {
            self.rect(x, y, w, h, 6, self.sub);
            self.rect(x + 1, y + 1, w - 2, h - 2, 5, bg);
        }
        bg
    }

    fn switch(&self, on: bool, id: Action) {
        let (_, y) = id.bounds().center();
        if self.focus == id {
            self.rect(296, y - 15, 46, 30, 15, self.sub);
            self.rect(297, y - 14, 44, 28, 14, self.bg)
        }
        self.rect(
            299,
            y - 12,
            40,
            24,
            12,
            if on { self.accent } else { self.sub },
        );
        self.rect(
            if on { 318 } else { 302 },
            y - 9,
            18,
            18,
            9,
            if on { self.inv } else { 0xffffff },
        )
    }

    fn radio(&self, id: Action, t: &str, on: bool) {
        let x = id.bounds().x;
        let (_, y) = id.bounds().center();
        let c = if on {
            self.accent
        } else if self.hover == id {
            self.fg
        } else {
            self.sub
        };

        let frame = usize::from(self.bg != 0xffffff) * 2 + usize::from(!on);
        let pixels = include_bytes!("../assets/radio.bin");
        unsafe {
            let mut info = BITMAPINFO::default();
            info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as _;
            info.bmiHeader.biWidth = 48;
            info.bmiHeader.biHeight = -48;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 24;
            StretchDIBits(
                self.dc,
                x,
                y - 8,
                16,
                16,
                0,
                0,
                48,
                48,
                pixels[frame * 6912..].as_ptr() as _,
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
        self.text(
            (x + 22, y, 120),
            (13, 600),
            if self.hover == id || self.focus == id {
                self.fg
            } else {
                c
            },
            t,
            0,
        );
        if self.focus == id {
            self.rect(x, y + 12, 48, 1, 0, c)
        }
    }

    fn header(&self, model: &Ui, p: bool) {
        self.rect(0, 0, 359, 49, 0, self.top);
        self.rect(0, 48, 359, 1, 0, self.line);
        unsafe {
            DrawIconEx(
                self.dc,
                17,
                13,
                LoadIconW(
                    windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(nil()),
                    1 as _,
                ),
                23,
                23,
                0,
                nil(),
                DI_NORMAL,
            );
        }
        self.text((49, 24, 62), (13, 700), self.fg, "Loaderly", 0);
        self.text((112, 24, 40), (14, 500), self.sub, "Color", 0);
        if p {
            self.rect(152, 16, 1, 16, 0, self.line);
            self.small(164, 24, "Settings")
        } else {
            self.rect(282, 16, 1, 16, 0, self.line)
        }
        for (id, k) in [
            (CloseButton, 6),
            (Minimize, 5),
            (ToggleTheme, if model.cfg.dark { 4 } else { 3 }),
            (ToggleSound, if model.cfg.mute { 2 } else { 1 }),
            (OpenSettings, 0),
        ] {
            if p && id != CloseButton {
                continue;
            }
            let (x, _) = id.bounds().center();
            let b = self.pad(id, self.top);
            self.glyph(k, x, 24, self.sub, b)
        }
    }

    fn main(&self, model: &Ui) {
        let color::ColorInfo {
            rgb: c,
            light: b,
            name,
            values,
        } = details(&model.hex);
        let ink = if b { 0x0a0a0c } else { 0xffffff };
        self.rect(0, 49, 359, 149, 0, c);
        self.text((20, 134, 315), (15, 600), ink, name, 0);
        self.text((18, 168, 320), (36, 600), ink, &model.hex, 0);
        if model.flash == Flash::AutoCopied {
            self.text((15, 70, 325), (13, 600), ink, "HEX copied", DT_RIGHT)
        }
        if model.flash == Flash::Failed || model.key.is_empty() {
            self.text(
                (15, 70, 325),
                (12, 600),
                ink,
                if model.flash == Flash::Failed {
                    "Copy failed"
                } else {
                    "Shortcut busy. Use Pick color."
                },
                DT_RIGHT,
            )
        }
        let button = if self.hover == PickColor {
            if model.cfg.dark {
                0xededed
            } else {
                0x303030
            }
        } else {
            self.accent
        };
        let bounds = PickColor.bounds();
        let (_, center_y) = bounds.center();
        self.rect(bounds.x, bounds.y, bounds.width, bounds.height, 8, button);
        if self.focus == PickColor {
            self.rect(
                bounds.x + 2,
                bounds.y + 2,
                bounds.width - 4,
                bounds.height - 4,
                7,
                self.inv,
            );
            self.rect(
                bounds.x + 3,
                bounds.y + 3,
                bounds.width - 6,
                bounds.height - 6,
                6,
                self.accent,
            )
        }
        let keys: Vec<_> = model.key.split('+').filter(|v| !v.is_empty()).collect();
        let width: i32 = keys
            .iter()
            .map(|k| (k.len() as i32 * 6 + 4).max(22) + 4)
            .sum();
        let x = bounds.x + (bounds.width - 103 - width) / 2;
        self.glyph(7, x + 9, center_y, self.inv, button);
        self.text((x + 24, center_y, 78), (15, 500), self.inv, "Pick color", 0);
        let mut left = x + 103;
        for k in keys {
            let w = (k.len() as i32 * 6 + 4).max(22);
            self.rect(left, center_y - 11, w, 22, 6, self.sel);
            self.text((left, center_y, w), (11, 500), self.fg, k, DT_CENTER);
            left += w + 4
        }
        for format in Format::ALL {
            let i = format as usize;
            let id = CopyColor(format);
            let (_, y) = id.bounds().center();
            self.rect(20, y - 20, 319, 1, 0, self.line);
            self.small(20, y, ["HEX", "RGB", "HSL"][i]);
            let value = Value(format).bounds();
            self.text(
                (value.x + 1, y, value.width - 1),
                (13, 500),
                self.fg,
                &values[i],
                0,
            );
            let bg = self.pad(id, self.bg);
            self.glyph(
                if model.flash == Flash::Copied(format) {
                    9
                } else {
                    8
                },
                281,
                y,
                self.sub,
                bg,
            );
            self.small(
                294,
                y,
                if model.flash == Flash::Copied(format) {
                    "Copied"
                } else {
                    "Copy"
                },
            )
        }
        self.rect(0, 367, 359, 1, 0, self.line);
        let starter = model.cfg.recent.is_empty();
        self.glyph(if starter { 11 } else { 10 }, 28, 386, self.fg, self.bg);
        self.label(
            42,
            386,
            if starter {
                "Starter palette"
            } else {
                "Recent colors"
            },
        );
        if !starter {
            self.pad(ClearHistory, self.bg);
            self.small(308, 386, "Clear")
        }
        for (i, t) in model.cfg.palette().iter().enumerate() {
            let layout::Bounds {
                x,
                y,
                width,
                height,
            } = Swatch(i).bounds();
            let color::ColorInfo {
                rgb: c, light: b, ..
            } = details(t);
            let id = Swatch(i);
            if model.hex == *t || self.focus == id || self.hover == id {
                self.rect(x - 3, y - 3, width + 6, height + 6, 7, self.fg);
                self.rect(x - 2, y - 2, width + 4, height + 4, 6, self.bg)
            }
            self.rect(x, y, width, height, 5, self.line);
            self.rect(x + 1, y + 1, width - 2, height - 2, 4, c);
            if model.hex == *t {
                self.glyph(
                    9,
                    x + width / 2,
                    y + height / 2,
                    if b { 0 } else { 0xffffff },
                    c,
                )
            }
        }
        self.rect(0, 449, 359, 32, 0, self.nav);
        self.rect(0, 449, 359, 1, 0, self.line);
        self.pad(OpenWebsite, self.nav);
        self.small(18, 465, "Loaderly.app");
        self.glyph(12, 99, 465, self.sub, self.nav);
        self.pad(SettingsLink, self.nav);
        self.text(
            (188, 465, 131),
            (12, 400),
            self.sub,
            if model.cfg.auto {
                "Auto-copy HEX on"
            } else {
                "Picker settings"
            },
            DT_RIGHT,
        );
        self.glyph(0, 332, 465, self.sub, self.nav);
    }

    fn settings(&self, model: &Ui) {
        self.rect(48, 55, 263, 46, 13, self.nav);
        let tab = layout::tab_bounds(model.slide);
        self.rect(tab.x, tab.y, tab.width, tab.height, 8, self.sel);
        for (i, (t, k)) in [("General", 0), ("Shortcut", 13), ("Sounds", 1)]
            .iter()
            .enumerate()
        {
            let section = Section::ALL[i];
            let x = Tab(section).bounds().x;
            let on = model.tab == section;
            let c = if on || self.hover == Tab(section) {
                self.fg
            } else {
                self.sub
            };
            self.glyph(*k, x + 16, 78, c, if on { self.sel } else { self.nav });
            self.text((x + 25, 78, 57), (12, 500), c, t, 0);
            if self.focus == Tab(section) {
                self.rect(x + 10, 94, 62, 1, 0, c)
            }
        }
        let cfg = &model.cfg;
        match model.tab {
            Section::General => {
                for y in [204, 266, 329] {
                    self.rect(20, y, 319, 1, 0, self.line)
                }
                for (y, t, a) in [
                    (
                        122,
                        "When I close the window",
                        if cfg.background {
                            "Keep the picker in the system tray."
                        } else {
                            "Exit Loaderly Color and release the shortcut."
                        },
                    ),
                    (
                        224,
                        "Start with Windows",
                        if model.note.starts_with("Startup") {
                            "Startup change failed."
                        } else {
                            "Launch in the system tray."
                        },
                    ),
                    (286, "Auto-copy HEX", "Copy after each screen pick."),
                    (349, "Appearance", "Choose the theme for both windows."),
                ] {
                    self.text((20, y, 319), (15, 600), self.fg, t, 0);
                    self.text((20, y + 22, 319), (13, 400), self.sub, a, 0)
                }
                self.radio(KeepRunning, "Keep running", cfg.background);
                self.radio(QuitOnClose, "Quit app", !cfg.background);
                self.switch(model.startup, ToggleStartup);
                self.switch(cfg.auto, ToggleAutoCopy);
                self.radio(LightTheme, "Light", !cfg.dark);
                self.radio(DarkTheme, "Dark", cfg.dark);
            }
            Section::Shortcut => {
                self.glyph(13, 28, 148, self.fg, self.bg);
                self.label(44, 148, "Global shortcut");
                self.pad(ResetKey, self.bg);
                self.small(251, 148, "Restore default");
                for (i, t) in ["Ctrl", "Alt", "Shift"].iter().enumerate() {
                    let x = Modifier(i).bounds().x;
                    let on = model.mods & (1 << i) != 0;
                    self.pad(Modifier(i), if on { self.accent } else { self.ctrl });
                    self.text(
                        (x, 187, 76),
                        (13, 500),
                        if on && self.hover != Modifier(i) {
                            self.inv
                        } else {
                            self.fg
                        },
                        t,
                        DT_CENTER,
                    )
                }
                self.small(273, 187, "+");
                self.rect(289, 170, 50, 34, 6, self.accent);
                self.text(
                    (289, 187, 50),
                    (13, 600),
                    self.inv,
                    &model.letter.to_string(),
                    DT_CENTER,
                );
                for (i, k) in LETTERS.chars().enumerate() {
                    let layout::Bounds { x, y, .. } = Letter(i).bounds();
                    let on = model.letter == k;
                    self.pad(Letter(i), if on { self.accent } else { self.ctrl });
                    self.text(
                        (x, y + 15, 30),
                        (13, 500),
                        if on && self.hover != Letter(i) {
                            self.inv
                        } else {
                            self.fg
                        },
                        &k.to_string(),
                        DT_CENTER,
                    );
                }
                let text = if model.mods & 3 == 0 {
                    "Choose Ctrl or Alt.".into()
                } else if model.note.is_empty() {
                    format!("Active: {}", model.key)
                } else {
                    model.note.clone()
                };
                self.text((20, 382, 198), (12, 400), self.sub, &text, 0);
                self.pad(
                    SaveKey,
                    if model.can_save() {
                        self.accent
                    } else {
                        self.sub
                    },
                );
                self.text(
                    (217, 382, 122),
                    (13, 500),
                    if self.hover == SaveKey {
                        self.fg
                    } else {
                        self.inv
                    },
                    "Save shortcut",
                    DT_CENTER,
                );
            }
            _ => {
                for y in [184, 308] {
                    self.rect(20, y, 319, 1, 0, self.line)
                }
                self.text((20, 130, 220), (15, 600), self.fg, "Sound effects", 0);
                self.small(20, 153, "Play feedback for picks, copies and actions.");
                self.switch(!cfg.mute, SoundSwitch);
                self.text((20, 216, 220), (15, 600), self.fg, "Sound level", 0);
                self.small(
                    20,
                    239,
                    &if cfg.mute {
                        "Muted".into()
                    } else {
                        format!("{}%", cfg.volume)
                    },
                );
                self.pad(Speaker, self.bg);
                self.glyph(if cfg.mute { 2 } else { 1 }, 35, 271, self.sub, self.bg);
                let thumb = layout::thumb(cfg.volume);
                let f = thumb.x + 8 - layout::TRACK_LEFT;
                self.rect(
                    layout::TRACK_LEFT,
                    268,
                    layout::TRACK_WIDTH,
                    6,
                    3,
                    self.line,
                );
                if f > 0 {
                    self.rect(layout::TRACK_LEFT, 268, f, 6, 3, self.accent)
                }
                self.rect(thumb.x, thumb.y, thumb.width, thumb.height, 8, self.accent);
                self.rect(
                    thumb.x + 2,
                    265,
                    12,
                    12,
                    6,
                    if self.focus == VolumeSlider {
                        self.sub
                    } else {
                        self.inv
                    },
                );
                self.text((20, 341, 220), (15, 600), self.fg, "Preview sounds", 0);
                self.small(20, 364, "Listen to each action.");
                for (i, t) in ["Pick", "Copy", "Save"].iter().enumerate() {
                    let x = Preview(i).bounds().x;
                    self.pad(Preview(i), self.ctrl);
                    self.text(
                        (x, 395, 63),
                        (13, 500),
                        if cfg.mute { self.sub } else { self.fg },
                        t,
                        DT_CENTER,
                    )
                }
            }
        }
        self.rect(0, 432, 359, 49, 0, self.nav);
        self.rect(0, 432, 359, 1, 0, self.line);
        self.pad(CheckUpdate, self.nav);
        let status = model.update.label();
        self.text(
            (20, 457, 215),
            (12, 500),
            self.fg,
            &format!("1.0   /   {status}"),
            0,
        );
        self.pad(CloseSettings, self.accent);
        self.text(
            (251, 457, 88),
            (13, 500),
            if self.hover == CloseSettings {
                self.fg
            } else {
                self.inv
            },
            "Done",
            DT_CENTER,
        )
    }
}

pub unsafe fn paint(h: HWND, model: &Ui, p: bool) {
    if IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
        return;
    }
    let mut r = RECT::default();
    GetClientRect(h, &mut r);
    if r.right <= 0 || r.bottom <= 0 {
        return;
    }
    let out = GetDC(h);
    let dc = CreateCompatibleDC(out);

    let scale = if r.right < 600 { 3 } else { 2 };
    let (width, height) = (r.right * scale, r.bottom * scale);
    let bmp = CreateCompatibleBitmap(out, width, height);
    let old = SelectObject(dc, bmp);
    SetMapMode(dc, MM_ANISOTROPIC);
    SetWindowExtEx(dc, layout::WIDTH, layout::HEIGHT, nil());
    SetViewportExtEx(dc, width, height, nil());
    SetBkMode(dc, TRANSPARENT as _);
    let [bg, fg, sub, line, ctrl, sel, accent, inv, top, nav] = if model.cfg.dark {
        [
            0x181818, 0xe8e8e8, 0xa3a3a3, 0x383838, 0x292929, 0x353535, 0xffffff, 0x181818,
            0x202020, 0x1d1d1d,
        ]
    } else {
        [
            0xffffff, 0x242424, 0x666666, 0xdcdcdc, 0xf0f0f0, 0xe5e5e5, 0x181818, 0xffffff,
            0xfafafa, 0xf7f7f7,
        ]
    };
    let d = Draw {
        dc,
        bg,
        fg,
        sub,
        line,
        ctrl,
        sel,
        accent,
        inv,
        top,
        nav,
        hover: if p == model.active { model.hover } else { Idle },
        focus: if p == model.active { model.focus } else { Idle },
    };
    d.rect(0, 0, 359, 481, 0, bg);
    d.header(model, p);
    if p {
        d.settings(model)
    } else {
        d.main(model)
    }
    SetMapMode(dc, MM_TEXT);
    let mode = SetStretchBltMode(out, HALFTONE);
    SetBrushOrgEx(out, 0, 0, nil());
    StretchBlt(
        out, 0, 0, r.right, r.bottom, dc, 0, 0, width, height, SRCCOPY,
    );
    SetStretchBltMode(out, mode);
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
    ReleaseDC(h, out);
}
