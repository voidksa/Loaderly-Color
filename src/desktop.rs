use super::*;
use windows_sys::{
    core::w,
    Win32::{System::LibraryLoader::GetModuleHandleW, UI::Shell::*},
};
const TRAY: u32 = WM_APP + 410;
const OPEN: u32 = TRAY + 1;
pub unsafe fn existing() -> bool {
    let hwnd = FindWindowW(nil(), w!("Loaderly Color"));
    if !hwnd.is_null() && !GetPropW(hwnd, w!("Loaderly.Color.Instance")).is_null() {
        SetForegroundWindow(hwnd);
        PostMessageW(hwnd, OPEN, 0, 0);
        return true;
    }
    false
}

pub unsafe fn tray(hwnd: HWND, action: u32) -> bool {
    let mut n = NOTIFYICONDATAW::default();
    n.cbSize = std::mem::size_of_val(&n) as _;
    n.hWnd = hwnd;
    n.uID = 1;
    n.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
    n.uCallbackMessage = TRAY;
    n.hIcon = LoadIconW(GetModuleHandleW(nil()), 1 as _);
    for (slot, character) in n
        .szTip
        .iter_mut()
        .zip("Loaderly Color • Open picker settings with right-click".encode_utf16())
    {
        *slot = character
    }
    Shell_NotifyIconW(action, &n) != 0
}

pub unsafe fn install(hwnd: HWND, proxy: Proxy) -> bool {
    let ptr = Box::into_raw(Box::new(proxy)) as usize;
    if SetWindowSubclass(hwnd, Some(events), 1, ptr) == 0 {
        drop(Box::from_raw(ptr as *mut Proxy));
        return false;
    }
    SetPropW(hwnd, w!("Loaderly.Color.Instance"), 1 as _);
    let icon = LoadIconW(GetModuleHandleW(nil()), 1 as _);
    for size in [0, 1] {
        SendMessageW(hwnd, WM_SETICON, size, icon as _);
    }
    tray(hwnd, NIM_ADD)
}

pub unsafe fn close(hwnd: HWND) {
    tray(hwnd, NIM_DELETE);
    RemovePropW(hwnd, w!("Loaderly.Color.Instance"));
}

unsafe extern "system" fn events(
    hwnd: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
    _: usize,
    data: usize,
) -> isize {
    let send = |event| {
        let _ = (&*(data as *const Proxy)).send_event(event);
    };
    match message {
        WM_MEASUREITEM if wparam == 0 && lparam != 0 => {
            let item = &mut *(lparam as *mut windows_sys::Win32::UI::Controls::MEASUREITEMSTRUCT);
            if item.CtlType == 1 && (1..=4).contains(&item.itemData) {
                let dpi = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(hwnd);
                item.itemHeight = (if item.itemData == 4 { 42 } else { 36 }) * dpi / 96;
                item.itemWidth = 186 * dpi / 96;
                return 1;
            }
            return DefSubclassProc(hwnd, message, wparam, lparam);
        }
        WM_DRAWITEM if wparam == 0 && lparam != 0 => {
            let item = &*(lparam as *const windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT);
            if item.CtlType == 1 && (1..=4).contains(&item.itemData) {
                paint_menu(item);
                return 1;
            }
            return DefSubclassProc(hwnd, message, wparam, lparam);
        }
        WM_HOTKEY if hotkey::owns(wparam) => send(AppEvent::Pick),
        OPEN => send(AppEvent::Open),
        TRAY => match lparam as u32 {
            WM_LBUTTONUP => send(AppEvent::Open),
            WM_RBUTTONUP => {
                let id = show_menu(hwnd);
                match id {
                    1 => send(AppEvent::Open),
                    2 => send(AppEvent::Pick),
                    3 => send(AppEvent::Settings),
                    4 => send(AppEvent::Quit),
                    _ => {}
                }
            }
            _ => {}
        },
        WM_NCDESTROY => {
            RemoveWindowSubclass(hwnd, Some(events), 1);
            drop(Box::from_raw(data as *mut Proxy));
            return DefSubclassProc(hwnd, message, wparam, lparam);
        }
        _ => {
            if message >= 0xc000 && message == RegisterWindowMessageW(w!("TaskbarCreated")) {
                tray(hwnd, NIM_ADD);
            }
            return DefSubclassProc(hwnd, message, wparam, lparam);
        }
    }
    0
}

thread_local! {pub static DARK:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};}
unsafe fn paint_menu(i: &windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT) {
    let n = i.itemData - 1;
    let dc = i.hDC;
    let dark = DARK.get();
    let selected = i.itemState & 1 != 0;
    let mut r = i.rcItem;
    let scale = (r.bottom - r.top) as f32 / if n == 3 { 42. } else { 36. };
    let px = |x: i32| (x as f32 * scale).round() as i32;
    let fill = |r: RECT, c| {
        let brush = CreateSolidBrush(c);
        FillRect(dc, &r, brush);
        DeleteObject(brush);
    };
    fill(r, if dark { 0x252525 } else { 0xffffff });
    if n == 3 {
        r.top += px(6);
        fill(
            RECT {
                left: r.left + px(10),
                right: r.right - px(10),
                top: r.top - px(3),
                bottom: r.top - px(3) + 1,
            },
            if dark { 0x383838 } else { 0xdcdcdc },
        );
    }
    if selected {
        let region = CreateRoundRectRgn(
            r.left + px(4),
            r.top + px(1),
            r.right - px(4),
            r.bottom - px(1),
            px(13),
            px(13),
        );
        let brush = CreateSolidBrush(if dark { 0x353535 } else { 0xe5e5e5 });
        FillRgn(dc, region, brush);
        DeleteObject(region);
        DeleteObject(brush);
    }
    let old = SaveDC(dc);
    SetBkMode(dc, TRANSPARENT as _);
    SetTextColor(
        dc,
        if n == 3 && selected {
            if dark {
                0x8585ff
            } else {
                0x2626b0
            }
        } else if dark {
            0xe8e8e8
        } else {
            0x242424
        },
    );
    for icon in [true, false] {
        let f = CreateFontW(
            -px(if icon { 16 } else { 14 }),
            0,
            0,
            0,
            if icon { 400 } else { 500 },
            0,
            0,
            0,
            1,
            0,
            0,
            4,
            0,
            if icon {
                w!("Segoe MDL2 Assets")
            } else {
                typography::face(500)
            },
        );
        let prev = SelectObject(dc, f);
        let mut txt = if icon {
            vec![[0xe8a7, 0xe2b1, 0xe713, 0xe7e8][n]]
        } else {
            ["Open Loaderly Color", "Pick color", "Settings", "Quit"][n]
                .encode_utf16()
                .collect()
        };
        let mut text_bounds = RECT {
            left: r.left + px(if icon { 15 } else { 44 }),
            ..r
        };
        DrawTextW(
            dc,
            txt.as_mut_ptr(),
            txt.len() as _,
            &mut text_bounds,
            DT_SINGLELINE | DT_VCENTER | DT_LEFT,
        );
        SelectObject(dc, prev);
        DeleteObject(f);
    }
    RestoreDC(dc, old);
}

unsafe fn show_menu(hwnd: HWND) -> i32 {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return 0;
    }
    let background = CreateSolidBrush(if DARK.get() { 0x252525 } else { 0xffffff });
    let mut info = MENUINFO::default();
    info.cbSize = std::mem::size_of_val(&info) as _;
    info.fMask = MIM_BACKGROUND;
    info.hbrBack = background;
    SetMenuInfo(menu, &info);
    for i in 1..=4usize {
        AppendMenuW(menu, MF_OWNERDRAW, i, i as _);
    }
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    SetForegroundWindow(hwnd);
    let id = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        p.x,
        p.y,
        0,
        hwnd,
        nil(),
    );
    DestroyMenu(menu);
    DeleteObject(background);
    PostMessageW(hwnd, WM_NULL, 0, 0);
    id
}
