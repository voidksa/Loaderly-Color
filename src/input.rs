use super::*;
pub type Proxy = tao::event_loop::EventLoopProxy<AppEvent>;
pub enum AppEvent {
    Close,
    Done,
    Open,
    Settings,
    Quit,
    Pick,
    Release(Status),
    Timer(usize),
    Input {
        message: u32,
        settings: bool,
        x: i32,
        y: i32,
    },
}

pub const MOUSE_LEAVE: u32 = 0x02a3;
pub const FLASH_TIMER: usize = 501;
pub const SLIDE_TIMER: usize = 502;
pub const UPDATE_TIMER: usize = 503;
pub unsafe fn hook(h: HWND, p: usize, s: Proxy) -> bool {
    let data = Box::into_raw(Box::new(s));
    if windows_sys::Win32::UI::Shell::SetWindowSubclass(h, Some(input), 9 + p, data as usize) == 0 {
        drop(Box::from_raw(data));
        return false;
    }
    true
}

unsafe extern "system" fn input(h: HWND, m: u32, a: usize, b: isize, i: usize, d: usize) -> isize {
    use windows_sys::Win32::UI::Shell::*;
    let s = d as *mut Proxy;
    match m {
        MOUSE_LEAVE => {
            (*s).send_event(AppEvent::Input {
                message: m,
                settings: i == 10,
                x: 0,
                y: 0,
            })
            .ok();
        }
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_KEYDOWN => {
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            if m == WM_MOUSEMOVE {
                let mut tracking = TRACKMOUSEEVENT::default();
                tracking.cbSize = std::mem::size_of_val(&tracking) as _;
                tracking.hwndTrack = h;
                tracking.dwFlags = TME_LEAVE;
                TrackMouseEvent(&mut tracking);
            }
            let x = if m == WM_KEYDOWN {
                a as i32
            } else {
                logical_coordinate(b as i16, layout::WIDTH, r.right)
            };
            let y = logical_coordinate((b >> 16) as i16, layout::HEIGHT, r.bottom);
            if m == WM_LBUTTONDOWN
                && ((i == 10
                    && (layout::TRACK_LEFT - 8..layout::TRACK_LEFT + layout::TRACK_WIDTH + 8)
                        .contains(&x)
                    && (260..282).contains(&y))
                    || (i == 9 && PickColor.bounds().contains(x, y)))
            {
                SetCapture(h);
            }
            if m == WM_LBUTTONUP && GetCapture() == h {
                ReleaseCapture();
            }
            (*s).send_event(AppEvent::Input {
                message: m,
                settings: i == 10,
                x,
                y,
            })
            .ok();
        }
        WM_TIMER if matches!(a, FLASH_TIMER | SLIDE_TIMER | UPDATE_TIMER) => {
            (*s).send_event(AppEvent::Timer(a)).ok();
            return 0;
        }
        WM_NCDESTROY => {
            RemoveWindowSubclass(h, Some(input), i);
            drop(Box::from_raw(s))
        }
        _ => {}
    }
    DefSubclassProc(h, m, a, b)
}

#[derive(Default)]
pub struct Gesture {
    pub drag: bool,
    pick_armed: bool,
}

impl Gesture {
    pub fn handle(
        &mut self,
        model: &mut ui::Ui,
        has_settings: bool,
        message: u32,
        settings: bool,
        x: i32,
        y: i32,
    ) -> Option<Action> {
        let Self { drag, pick_armed } = self;
        if settings && !has_settings {
            return None;
        }
        if message == MOUSE_LEAVE && settings != model.active {
            return None;
        }
        let switched = settings != model.active;
        if switched {
            model.active = settings;
            model.hover = Idle;
            model.focus = Idle
        }

        let hit = model.hit(x, y);
        Some(match message {
            MOUSE_LEAVE => {
                model.hover = Idle;
                Idle
            }
            WM_MOUSEMOVE if *drag && settings => VolumeSlider,
            WM_MOUSEMOVE => {
                if !switched && model.hover == hit {
                    return None;
                }
                model.hover = hit;
                Idle
            }
            WM_LBUTTONDOWN => {
                model.focus = Idle;
                model.hover = hit;
                *drag = hit == VolumeSlider;

                *pick_armed = !settings && hit == PickColor;
                if *pick_armed {
                    Idle
                } else {
                    hit
                }
            }
            WM_LBUTTONUP if std::mem::take(pick_armed) => {
                if !settings && hit == PickColor {
                    PickColor
                } else {
                    Idle
                }
            }
            WM_LBUTTONUP => {
                if *drag {
                    *drag = false;
                    model.save();
                    model.cfg.sound(Cue::Glint, 0.85)
                }
                return None;
            }
            WM_KEYDOWN => match x {
                9 => {
                    let list = model.stops();
                    let n = list.len();
                    let reverse = unsafe { GetKeyState(VK_SHIFT as i32) } < 0;
                    let current = list
                        .iter()
                        .position(|i| *i == model.focus)
                        .unwrap_or(if reverse { 0 } else { n - 1 });
                    model.focus = list[(current + if reverse { n - 1 } else { 1 }) % n];
                    Idle
                }
                13 | 32 if model.focus == VolumeSlider => Idle,
                13 | 32 => model.focus,
                27 if settings => CloseSettings,
                67 if unsafe { GetKeyState(VK_CONTROL as i32) } < 0 => CopyColor(Format::Hex),
                37..=40 if settings => {
                    let step = if x == 37 || x == 38 { -1 } else { 1 };
                    if matches!(
                        model.focus,
                        KeepRunning | QuitOnClose | LightTheme | DarkTheme
                    ) {
                        model.focus = match model.focus {
                            KeepRunning => QuitOnClose,
                            QuitOnClose => KeepRunning,
                            LightTheme => DarkTheme,
                            _ => LightTheme,
                        };
                        model.focus
                    } else if model.focus == VolumeSlider {
                        model.cfg.volume = (model.cfg.volume as i32 + step * 5).clamp(0, 100) as u8;
                        model.save();
                        Idle
                    } else {
                        Tab(model.tab.offset(step))
                    }
                }
                48..=57 | 65..=90 if settings && model.tab == Section::Shortcut => {
                    model.letter = x as u8 as char;
                    model.note.clear();
                    Idle
                }
                _ => return None,
            },
            _ => return None,
        })
    }
}

#[test]
fn pick_requires_press_and_release_inside() {
    let mut model = ui::Ui::new(Config::default(), String::new(), false);
    let mut gesture = Gesture::default();
    let mut pointer = |message, x| gesture.handle(&mut model, false, message, false, x, 224);
    assert_eq!(pointer(WM_LBUTTONUP, 172), None);
    assert_eq!(pointer(WM_LBUTTONDOWN, 172), Some(Idle));
    assert_eq!(pointer(WM_LBUTTONUP, 339), Some(Idle));
    assert_eq!(pointer(WM_LBUTTONDOWN, 20), Some(Idle));
    assert_eq!(pointer(WM_LBUTTONUP, 338), Some(PickColor));
    assert_eq!(pointer(WM_LBUTTONUP, 338), None);
}

fn logical_coordinate(pixel: i16, logical: i32, physical: i32) -> i32 {
    (i32::from(pixel) * logical + logical / 2).div_euclid(physical.max(1))
}

#[test]
fn dpi_scaling_preserves_pixel_centers() {
    for width in [359, 449, 539, 718] {
        for x in 0..width {
            let mapped = logical_coordinate(x as i16, layout::WIDTH, width);
            assert_eq!(mapped, ((2 * x + 1) * layout::WIDTH) / (2 * width));
        }
        assert!(logical_coordinate(-1, 359, width) < 0);
    }
}
