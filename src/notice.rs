const DISMISS_TIMER: usize = 1;
const DISPLAY_MS: u32 = 2000;
use super::*;
use windows_sys::{core::w, Win32::System::LibraryLoader::GetModuleHandleW};
thread_local! {static ACTIVE:std::cell::Cell<HWND>=const{std::cell::Cell::new(nil())};}
pub unsafe fn dismiss() {
    let hwnd = ACTIVE.replace(nil());
    if !hwnd.is_null() {
        DestroyWindow(hwnd);
    }
}

pub unsafe fn show(hex: &str, ok: bool) {
    dismiss();
    let instance = GetModuleHandleW(nil());
    let class = w!("LoaderlyNotice");
    RegisterClassW(&WNDCLASSW {
        lpfnWndProc: Some(events),
        hInstance: instance,
        lpszClassName: class,
        ..Default::default()
    });
    let mut cursor = POINT::default();
    GetCursorPos(&mut cursor);
    let mut monitor = MONITORINFO::default();
    monitor.cbSize = std::mem::size_of_val(&monitor) as _;
    GetMonitorInfoW(
        MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST),
        &mut monitor,
    );
    let r = monitor.rcWork;
    let label: Vec<u16> = format!("{}   {}\0", hex, if ok { "Copied" } else { "Copy failed" })
        .encode_utf16()
        .collect();
    let hwnd = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT,
        class,
        label.as_ptr(),
        WS_POPUP,
        r.right - 240,
        r.bottom - 90,
        220,
        56,
        nil(),
        nil(),
        instance,
        nil(),
    );
    if hwnd.is_null() {
        return;
    }
    ACTIVE.set(hwnd);
    let dpi = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(hwnd) as i32;
    let s = |v| v * dpi / 96;
    let width = s(if ok { 206 } else { 242 });
    let height = s(56);
    SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA);
    SetWindowRgn(
        hwnd,
        CreateRoundRectRgn(0, 0, width + 1, height + 1, s(20), s(20)),
        0,
    );
    SetWindowPos(
        hwnd,
        HWND_TOPMOST,
        r.right - width - s(20),
        r.bottom - height - s(20),
        width,
        height,
        SWP_NOACTIVATE | SWP_SHOWWINDOW,
    );
    if SetTimer(hwnd, DISMISS_TIMER, DISPLAY_MS, None) == 0 {
        dismiss()
    }
}

unsafe extern "system" fn events(hwnd: HWND, message: u32, a: usize, b: isize) -> isize {
    match message {
        WM_TIMER if a == DISMISS_TIMER => {
            KillTimer(hwnd, DISMISS_TIMER);
            dismiss();
            0
        }
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut paint);
            let mut r = RECT::default();
            GetClientRect(hwnd, &mut r);
            let s = |x| x * r.bottom / 56;
            let fill = |rect: RECT, c| {
                let brush = CreateSolidBrush(c);
                FillRect(dc, &rect, brush);
                DeleteObject(brush);
            };
            let dark = super::desktop::DARK.get();
            fill(r, if dark { 0x252525 } else { 0xffffff });
            let mut text = [0u16; 40];
            let n = GetWindowTextW(hwnd, text.as_mut_ptr(), 40);
            let rgb =
                crate::color::parse_hex(&String::from_utf16_lossy(&text[..7])).unwrap_or_default();
            fill(
                RECT {
                    left: s(14),
                    top: s(13),
                    right: s(44),
                    bottom: s(43),
                },
                if dark { 0x383838 } else { 0xdcdcdc },
            );
            fill(
                RECT {
                    left: s(15),
                    top: s(14),
                    right: s(43),
                    bottom: s(42),
                },
                rgb.swap_bytes() >> 8,
            );
            SetBkMode(dc, TRANSPARENT as _);
            for (x, size, weight, color, start, len) in [
                (55, 16, 600, if dark { 0xe8e8e8 } else { 0x242424 }, 0, 7),
                (
                    135,
                    13,
                    400,
                    if dark { 0xa3a3a3 } else { 0x666666 },
                    10,
                    (n - 10).max(0),
                ),
            ] {
                let font = CreateFontW(
                    -s(size),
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
                let old = SelectObject(dc, font);
                SetTextColor(dc, color);
                let mut area = RECT { left: s(x), ..r };
                DrawTextW(
                    dc,
                    text.as_mut_ptr().add(start),
                    len,
                    &mut area,
                    DT_SINGLELINE | DT_VCENTER | DT_LEFT,
                );
                SelectObject(dc, old);
                DeleteObject(font);
            }
            EndPaint(hwnd, &paint);
            0
        }
        _ => DefWindowProcW(hwnd, message, a, b),
    }
}
