use super::*;
use tao::platform::windows::WindowExtWindows;
pub fn size_and_center(window: &tao::window::Window, width: i32, height: i32) {
    unsafe {
        let hwnd = window.hwnd() as HWND;
        let mut info = MONITORINFO::default();
        info.cbSize = std::mem::size_of_val(&info) as _;
        if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return;
        }
        let r = info.rcWork;
        let f = window.scale_factor();
        let w = ((width as f64 * f).round() as i32).min(r.right - r.left - 16);
        let h = ((height as f64 * f).round() as i32).min(r.bottom - r.top - 16);
        window.set_inner_size(tao::dpi::PhysicalSize::new(
            w.max(1) as u32,
            h.max(1) as u32,
        ));
        window.set_outer_position(tao::dpi::PhysicalPosition::new(
            (r.left + r.right - w) / 2,
            (r.top + r.bottom - h) / 2,
        ));
    }
}

pub unsafe fn align(main: HWND, settings: HWND) {
    let mut r = RECT::default();
    if IsIconic(main) != 0 {
        let mut info = WINDOWPLACEMENT::default();
        info.length = std::mem::size_of_val(&info) as _;
        if GetWindowPlacement(main, &mut info) == 0 {
            return;
        }
        r = info.rcNormalPosition;
    } else if GetWindowRect(main, &mut r) == 0 {
        return;
    }
    SetWindowPos(
        settings,
        HWND_TOP,
        r.left,
        r.top,
        r.right - r.left,
        r.bottom - r.top,
        SWP_NOACTIVATE,
    );
}

pub unsafe fn pick(
    window: &tao::window::Window,
    settings: Option<&tao::window::Window>,
    model: &mut ui::Ui,
    mut hidden: bool,
) -> bool {
    let h = window.hwnd() as HWND;
    notice::dismiss();
    let minimized = window.is_minimized();
    if let Some(w) = settings {
        w.set_visible(false)
    }
    if !minimized {
        window.set_visible(false)
    }
    model.cfg.sound(Cue::Glide, 0.7);
    thread::sleep(std::time::Duration::from_millis(140));
    DwmFlush();
    let result = picker::run();
    let ok = matches!(result, picker::Outcome::Selected(_));
    match result {
        picker::Outcome::Selected(v) => {
            model.hex = v;
            model.cfg.remember(&model.hex);
            model.cfg.sound(Cue::Landed, 0.75);
            if model.cfg.auto {
                let copied = clipboard::copy(h, &model.hex);
                if hidden || minimized {
                    notice::show(&model.hex, copied)
                } else {
                    model.flash = if copied {
                        Flash::AutoCopied
                    } else {
                        Flash::Failed
                    };
                    SetTimer(h, FLASH_TIMER, 1400, None);
                }
            }
        }
        picker::Outcome::Cancelled => model.cfg.sound(Cue::Off, 0.8),
        picker::Outcome::Unavailable => model.cfg.sound(Cue::Deny, 0.9),
    }
    if !(hidden || minimized) || ok && !model.cfg.auto {
        hidden = false;
        window.set_visible(true);
        window.set_minimized(false);
        SetForegroundWindow(h);
    }
    if let Some(w) = settings {
        w.set_visible(true);
        w.set_focus()
    }
    hidden
}

pub unsafe fn open_settings(
    h: HWND,
    settings: &mut Option<tao::window::Window>,
    target: &tao::event_loop::EventLoopWindowTarget<AppEvent>,
    proxy: &Proxy,
    model: &mut ui::Ui,
) {
    if settings.is_none() {
        let Ok(w) = WindowBuilder::new()
            .with_title("Loaderly Color Settings")
            .with_decorations(false)
            .with_visible(false)
            .with_inner_size(LogicalSize::new(layout::WIDTH, layout::HEIGHT))
            .with_resizable(false)
            .with_maximizable(false)
            .with_minimizable(false)
            .build(target)
        else {
            window_error();
            return;
        };
        w.set_undecorated_shadow(true);
        let t = w.hwnd() as HWND;
        if !hook(t, 1, proxy.clone()) {
            window_error();
            return;
        }
        DwmSetWindowAttribute(t, 33, &2i32 as *const _ as _, 4);
        for size in [0, 1] {
            SendMessageW(t, WM_SETICON, size, SendMessageW(h, WM_GETICON, size, 0));
        }
        *settings = Some(w);
        model.reset();
        model.tab = Section::General;
        model.slide = 0.;
        model.startup = login::enabled();
    }
    let Some(w) = settings.as_ref() else {
        return;
    };
    let t = w.hwnd() as HWND;
    align(h, t);
    w.set_visible(true);
    w.set_focus();
    align(h, t);
    SetForegroundWindow(t);
    model.active = true;
    model.hover = Idle;
    model.focus = Idle;
    model.cfg.sound(Cue::Whisk, 0.7)
}
