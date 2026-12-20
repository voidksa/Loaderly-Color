#![windows_subsystem = "windows"]
use std::{ptr::null_mut as nil, thread};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
mod audio;
mod clipboard;
mod color;
mod controls;
mod desktop;
mod hotkey;
mod input;
mod layout;
mod login;
mod notice;
mod picker;
mod render;
mod settings;
mod state;
mod typography;
mod ui;
mod update;
mod windows;

use audio::Cue;
use color::details;
use controls::Action::*;
use controls::*;
use input::*;
use state::Config;
use update::Status;
use windows::size_and_center;

fn window_error() {
    unsafe {
        MessageBoxW(
            nil(),
            windows_sys::core::w!("Could not initialize the window."),
            windows_sys::core::w!("Loaderly Color"),
            MB_ICONERROR,
        );
    }
}

fn main() {
    if std::env::args_os().any(|arg| arg == "--licenses") {
        for text in [
            include_str!("../assets/Lucide-LICENSE.txt"),
            include_str!("../assets/UI-Stacks-LICENSE.txt"),
            include_str!("../assets/Inter-OFL.txt"),
        ] {
            let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
            unsafe {
                MessageBoxW(
                    nil(),
                    wide.as_ptr(),
                    windows_sys::core::w!("Loaderly Color | Notices"),
                    MB_OK,
                );
            }
        }
        return;
    }
    if unsafe { desktop::existing() } {
        return;
    }
    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let Ok(window) = WindowBuilder::new()
        .with_title("Loaderly Color")
        .with_decorations(false)
        .with_visible(false)
        .with_inner_size(LogicalSize::new(layout::WIDTH, layout::HEIGHT))
        .with_resizable(false)
        .with_maximizable(false)
        .build(&event_loop)
    else {
        window_error();
        return;
    };
    use tao::platform::windows::WindowExtWindows;
    size_and_center(&window, layout::WIDTH, layout::HEIGHT);
    window.set_undecorated_shadow(true);
    unsafe {
        DwmSetWindowAttribute(window.hwnd() as _, 3, &1i32 as *const _ as _, 4);
        DwmSetWindowAttribute(window.hwnd() as _, 33, &2i32 as *const _ as _, 4);
    }
    let proxy = event_loop.create_proxy();

    let hwnd = window.hwnd() as HWND;
    let tray = unsafe { desktop::install(hwnd, proxy.clone()) };
    let cfg = Config::load();
    let mut binding = 0;
    let mut key = String::new();
    for k in [cfg.hotkey.as_str(), "Ctrl+Shift+C", "Ctrl+Alt+C"] {
        if hotkey::bind(hwnd, &mut binding, &mut key, k) {
            break;
        }
    }
    desktop::DARK.set(cfg.dark);
    let mut model = ui::Ui::new(cfg, key, login::enabled());
    let mut preferences: Option<tao::window::Window> = None;
    let mut manual = false;
    update::start(proxy.clone());
    unsafe {
        SetTimer(hwnd, UPDATE_TIMER, 6 * 60 * 60 * 1000, None);
    }
    let mut gesture = Gesture::default();
    let mut hidden = tray && std::env::args().any(|action| action == "--background");
    unsafe {
        if !hook(hwnd, 0, proxy.clone()) {
            desktop::close(hwnd);
            window_error();
            return;
        }
    }
    if !hidden {
        window.set_visible(true);
        window.set_focus();
    }
    if std::env::args().any(|action| action == "--settings") {
        proxy.send_event(AppEvent::Settings).ok();
    }
    event_loop.run(move |event, target, control_flow| {
        *control_flow = ControlFlow::Wait;
        let event = match event {
            Event::RedrawRequested(i) => {
                if i == window.id() {
                    unsafe { render::paint(hwnd, &model, false) }
                } else if let Some(w) = &preferences {
                    unsafe { render::paint(w.hwnd() as _, &model, true) }
                }
                return;
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if window_id == window.id() {
                    AppEvent::Close
                } else {
                    AppEvent::Done
                }
            }
            Event::UserEvent(event) => event,
            _ => return,
        };
        let mut x = 0;
        let action = match event {
            AppEvent::Close => CloseMain,
            AppEvent::Done => CloseSettings,
            AppEvent::Open => RestoreMain,
            AppEvent::Settings => OpenSettings,
            AppEvent::Quit => QuitApp,
            AppEvent::Pick => PickColor,
            AppEvent::Timer(FLASH_TIMER) => {
                unsafe { KillTimer(hwnd, FLASH_TIMER) };
                model.flash = Flash::None;
                Idle
            }
            AppEvent::Timer(UPDATE_TIMER) => {
                if model.update != Status::Checking && !matches!(model.update, Status::Available(_))
                {
                    model.update = Status::Checking;
                    update::start(proxy.clone());
                }
                Idle
            }
            AppEvent::Release(status) => {
                model.update = status;
                if matches!(model.update, Status::Available(_)) {
                    unsafe { update::notify(hwnd, model.update.label()) }
                } else if !manual {
                    model.update = Status::Idle
                }
                manual = false;
                Idle
            }
            AppEvent::Timer(SLIDE_TIMER) => {
                let d = model.tab as u8 as f32 - model.slide;
                model.slide += d * 0.4;
                if d.abs() < 0.03 {
                    model.slide = model.tab as u8 as f32;
                    unsafe { KillTimer(hwnd, SLIDE_TIMER) };
                }
                Idle
            }
            AppEvent::Timer(_) => return,
            AppEvent::Input {
                message,
                settings,
                x: position,
                y,
            } => {
                x = position;
                let Some(action) =
                    gesture.handle(&mut model, preferences.is_some(), message, settings, x, y)
                else {
                    return;
                };
                action
            }
        };
        let action = controls::resolve(action, model.active, model.cfg.background);
        match action {
            CheckUpdate => {
                if matches!(model.update, Status::Available(_)) {
                    std::process::Command::new("explorer.exe")
                        .arg("https://github.com/voidksa/Loaderly-Color/releases/latest")
                        .spawn()
                        .ok();
                } else {
                    manual = true;
                    if model.update != Status::Checking {
                        model.update = Status::Checking;
                        update::start(proxy.clone());
                    }
                }
            }
            DragWindow => {
                let w = if model.active {
                    preferences.as_ref().unwrap_or(&window)
                } else {
                    &window
                };
                w.drag_window().ok();
            }
            Minimize => window.set_minimized(true),
            OpenSettings => {
                unsafe {
                    windows::open_settings(hwnd, &mut preferences, target, &proxy, &mut model)
                };
            }
            PickColor => {
                hidden =
                    unsafe { windows::pick(&window, preferences.as_ref(), &mut model, hidden) };
            }
            CopyColor(format) => {
                let ok =
                    unsafe { clipboard::copy(hwnd, &details(&model.hex).values[format as usize]) };
                model.flash = if ok {
                    Flash::Copied(format)
                } else {
                    Flash::Failed
                };
                model
                    .cfg
                    .sound(if ok { Cue::BubbleTap } else { Cue::Deny }, 0.95);
                unsafe { SetTimer(hwnd, FLASH_TIMER, 1150, None) };
            }
            ClearHistory => {
                model.cfg.recent.clear();
                model.cfg.sound(Cue::Crinkle, 0.65)
            }
            Swatch(index) => {
                if let Some(v) = model.cfg.palette().get(index) {
                    model.hex = v.clone();
                    model.cfg.sound(Cue::Glint, 0.8)
                }
            }
            OpenWebsite => {
                std::process::Command::new("explorer.exe")
                    .arg("https://loaderly.app/")
                    .spawn()
                    .ok();
            }
            CloseSettings => {
                preferences = None;
                model.active = false;
                model.focus = Idle;
                model.hover = Idle;
                gesture = Gesture::default();
                model.cfg.sound(Cue::Press, 1.0)
            }
            Tab(section) => {
                model.tab = section;
                model.cfg.sound(Cue::Whisk, 0.62);
                unsafe { SetTimer(hwnd, SLIDE_TIMER, 16, None) };
            }
            CloseMain => {
                gesture = Gesture::default();
                preferences = None;
                model.active = false;
                if tray {
                    hidden = true;
                    window.set_visible(false)
                } else {
                    window.set_minimized(true)
                }
            }
            RestoreMain => {
                hidden = false;
                window.set_visible(true);
                window.set_minimized(false);
                unsafe { ShowWindow(hwnd, SW_RESTORE) };
                unsafe { SetForegroundWindow(hwnd) };
            }
            QuitApp => {
                unsafe { desktop::close(hwnd) };
                *control_flow = ControlFlow::Exit;
                return;
            }
            _ => settings::apply(&mut model, hwnd, &mut binding, action, x),
        }
        if matches!(
            action,
            ToggleTheme
                | ToggleSound
                | PickColor
                | ClearHistory
                | KeepRunning
                | QuitOnClose
                | ToggleAutoCopy
                | LightTheme
                | DarkTheme
                | SaveKey
                | SoundSwitch
                | VolumeSlider
        ) && !gesture.drag
        {
            model.save()
        }
        if !hidden {
            window.request_redraw()
        }
        if let Some(w) = &preferences {
            w.request_redraw()
        }
    });
}
