use super::*;
use windows_sys::core::w;
const ACTIVATION_TIMER: usize = 91;
const MAGNET_RADIUS: i32 = 12;
const STEP_TIMER: usize = 90;
fn hex(c: u32) -> String {
    format!(
        "#{:02X}{:02X}{:02X}",
        c & 255,
        (c >> 8) & 255,
        (c >> 16) & 255
    )
}

pub enum Outcome {
    Selected(String),
    Cancelled,
    Unavailable,
}

pub unsafe fn run() -> Outcome {
    let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
    let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
    let width = GetSystemMetrics(SM_CXVIRTUALSCREEN);
    let height = GetSystemMetrics(SM_CYVIRTUALSCREEN);
    let screen = GetDC(nil());
    let source = CreateCompatibleDC(screen);
    let bmp = CreateCompatibleBitmap(screen, width, height);
    let old = SelectObject(source, bmp);
    let ok = !bmp.is_null()
        && BitBlt(
            source,
            0,
            0,
            width,
            height,
            screen,
            x,
            y,
            SRCCOPY | CAPTUREBLT,
        ) != 0;
    ReleaseDC(nil(), screen);
    let mut result = Outcome::Unavailable;
    if ok {
        let instance = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(nil());
        let class = w!("LoaderlyColorPick");
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(DefWindowProcW),
            hInstance: instance,
            lpszClassName: class,
            ..Default::default()
        });
        let win = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class,
            w!("Loaderly Picker"),
            WS_POPUP,
            x,
            y,
            width,
            height,
            nil(),
            nil(),
            instance,
            nil(),
        );
        if !win.is_null() {
            ShowWindow(win, SW_SHOW);
            SetForegroundWindow(win);
            SetFocus(win);

            let mut activated = GetForegroundWindow() == win;
            let opened = std::time::Instant::now();
            if !activated {
                SetTimer(win, ACTIVATION_TIMER, 50, None);
            }
            UpdateWindow(win);
            let dc = GetDC(win);
            let cursor = LoadCursorW(nil(), IDC_CROSS);
            let prev = SetCursor(cursor);
            let scale = (windows_sys::Win32::UI::HiDpi::GetDpiForWindow(win) as i32).max(96);
            let step = 12 * scale / 96;
            let side = step * 13;
            let bar = step * 6;
            let font = CreateFontW(
                -step - 4,
                0,
                0,
                0,
                600,
                0,
                0,
                0,
                1,
                0,
                0,
                4,
                0,
                typography::face(600),
            );
            let orig = SelectObject(dc, font);
            SetBkMode(dc, TRANSPARENT as _);
            SetTextColor(dc, 0xffffff);
            let black = GetStockObject(BLACK_BRUSH);
            let white = GetStockObject(WHITE_BRUSH);
            let mut previous: Option<(i32, i32)> = None;
            let mut msg = MSG::default();
            let mut repaint = true;
            let mut clicked = None;
            let mut anchor: Option<POINT> = None;
            let mut magnet = true;
            let mut tick = false;
            let mut waiting = false;
            let mut pressed = None;
            result = Outcome::Cancelled;
            'pick: loop {
                while PeekMessageW(&mut msg, nil(), 0, 0, PM_REMOVE) != 0 {
                    if msg.hwnd == win {
                        match msg.message {
                            WM_TIMER if msg.wParam == ACTIVATION_TIMER => {
                                if !activated
                                    && (opened.elapsed().as_secs() >= 8 || GetAsyncKeyState(27) < 0)
                                {
                                    break 'pick;
                                }
                            }
                            WM_TIMER if msg.wParam == STEP_TIMER => {
                                tick = true;
                            }
                            WM_LBUTTONDOWN => {
                                pressed = Some(anchor.unwrap_or(msg.pt));
                            }
                            WM_KEYDOWN if msg.wParam == 77 => {
                                if msg.lParam & (1 << 30) == 0 {
                                    magnet = !magnet;
                                    anchor = None;
                                }
                            }
                            WM_KEYDOWN if (37..=40).contains(&msg.wParam) => {
                                let mut q = anchor.unwrap_or(msg.pt);
                                match msg.wParam {
                                    37 => q.x -= 1,
                                    38 => q.y -= 1,
                                    39 => q.x += 1,
                                    _ => q.y += 1,
                                }
                                if !MonitorFromPoint(q, MONITOR_DEFAULTTONULL).is_null()
                                    && SetCursorPos(q.x, q.y) != 0
                                {
                                    anchor = Some(q);
                                }
                            }
                            WM_LBUTTONUP => {
                                if let Some(point) = pressed {
                                    clicked = Some(point);
                                    break;
                                }
                            }
                            WM_RBUTTONDOWN | WM_CLOSE => break 'pick,
                            WM_KEYDOWN if msg.wParam == 27 => break 'pick,
                            WM_KEYDOWN if msg.wParam == 13 => {
                                let mut p = POINT::default();
                                GetCursorPos(&mut p);
                                clicked = Some(anchor.unwrap_or(p));
                                break;
                            }
                            WM_PAINT => {
                                ValidateRect(win, nil());
                                repaint = true
                            }
                            WM_SETCURSOR => {
                                SetCursor(cursor);
                            }
                            _ => {
                                DispatchMessageW(&msg);
                            }
                        }
                    } else {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
                if !activated && GetForegroundWindow() == win {
                    activated = true;
                    KillTimer(win, ACTIVATION_TIMER);
                }
                if IsWindow(win) == 0
                    || (activated && GetForegroundWindow() != win && clicked.is_none())
                {
                    break;
                }
                let mut p = POINT::default();
                GetCursorPos(&mut p);
                if let Some(pt) = clicked {
                    p = pt
                }
                let raw = p;
                if let Some(fixed) = pressed.or(clicked) {
                    p = fixed;
                } else if let Some(q) = anchor {
                    let distance = (q.x - p.x).abs().max((q.y - p.y).abs());
                    if magnet && (1..=MAGNET_RADIUS).contains(&distance) {
                        if !waiting {
                            waiting = SetTimer(
                                win,
                                STEP_TIMER,
                                if distance <= 2 { 34 } else { 16 },
                                None,
                            ) != 0;
                        }
                        if waiting && !tick {
                            p = q;
                        } else if waiting {
                            p = step_pixel(q, p);
                            SetTimer(win, STEP_TIMER, 16, None);
                        }
                    }
                }
                tick = false;
                if waiting && (p.x == raw.x && p.y == raw.y || pressed.is_some() || !magnet) {
                    KillTimer(win, STEP_TIMER);
                    waiting = false;
                }

                anchor = Some(p);
                let a = p.x - x;
                let b = p.y - y;
                let color = GetPixel(source, a, b);
                if clicked.is_some() {
                    result = if color == u32::MAX {
                        Outcome::Unavailable
                    } else {
                        Outcome::Selected(hex(color))
                    };
                    break;
                }
                if repaint {
                    BitBlt(dc, 0, 0, width, height, source, 0, 0, SRCCOPY);
                    repaint = false;
                }
                if let Some((u, v)) = previous {
                    BitBlt(dc, u, v, side + 4, side + bar + 4, source, u, v, SRCCOPY);
                }
                let (u, v) = loupe_position(p, raw, x, y, side, bar);
                previous = Some((u, v));
                FillRect(
                    dc,
                    &RECT {
                        left: u,
                        top: v,
                        right: u + side + 4,
                        bottom: v + side + bar + 4,
                    },
                    black,
                );
                StretchBlt(
                    dc,
                    u + 2,
                    v + 2,
                    side,
                    side,
                    source,
                    a - 6,
                    b - 6,
                    13,
                    13,
                    SRCCOPY,
                );
                let cx = u + 2 + step * 6;
                let cy = v + 2 + step * 6;
                for (r, brush) in [(1, black), (0, white)] {
                    FrameRect(
                        dc,
                        &RECT {
                            left: cx - r,
                            top: cy - r,
                            right: cx + step + r,
                            bottom: cy + step + r,
                        },
                        brush,
                    );
                }
                let brush = CreateSolidBrush(color);
                FillRect(
                    dc,
                    &RECT {
                        left: u + step,
                        top: v + side + step + 2,
                        right: u + 3 * step,
                        bottom: v + side + 3 * step + 2,
                    },
                    brush,
                );
                DeleteObject(brush);
                let t: Vec<u16> = hex(color).encode_utf16().collect();
                TextOutW(
                    dc,
                    u + 4 * step,
                    v + side + step + 3,
                    t.as_ptr(),
                    t.len() as _,
                );
                let hint: Vec<u16> = if magnet { "M: Snap ON" } else { "M: Snap OFF" }
                    .encode_utf16()
                    .collect();
                SetTextColor(dc, if magnet { 0x9ee7a3 } else { 0xcccccc });
                TextOutW(
                    dc,
                    u + step,
                    v + side + step * 7 / 2,
                    hint.as_ptr(),
                    hint.len() as _,
                );
                SetTextColor(dc, 0xffffff);
                WaitMessage();
            }
            SetCursor(prev);
            SelectObject(dc, orig);
            DeleteObject(font);
            ReleaseDC(win, dc);
            DestroyWindow(win);
        }
    }
    SelectObject(source, old);
    DeleteObject(bmp);
    DeleteDC(source);
    result
}

#[test]
fn red() {
    assert_eq!(hex(255), "#FF0000");
    assert_eq!(hex(0x563412), "#123456");
}

fn step_pixel(current: POINT, target: POINT) -> POINT {
    POINT {
        x: current.x + (target.x - current.x).signum(),
        y: current.y + (target.y - current.y).signum(),
    }
}

#[test]
fn consecutive() {
    for n in -12i32..=12 {
        let mut a = POINT { x: 0, y: 0 };
        for i in 1..=n.abs() {
            a = step_pixel(a, POINT { x: n, y: -n });
            assert_eq!((a.x, a.y), (i * n.signum(), -i * n.signum()));
        }
    }
}

unsafe fn loupe_position(
    sample: POINT,
    cursor: POINT,
    x: i32,
    y: i32,
    side: i32,
    bar: i32,
) -> (i32, i32) {
    let mut monitor = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as _,
        ..Default::default()
    };
    GetMonitorInfoW(
        MonitorFromPoint(sample, MONITOR_DEFAULTTONEAREST),
        &mut monitor,
    );
    let bounds = monitor.rcMonitor;
    let left_offset = if cursor.x + side + 30 < bounds.right {
        cursor.x - x + 22
    } else {
        cursor.x - x - side - 24
    };
    let top_offset = (cursor.y - y + 20)
        .min(bounds.bottom - y - side - bar - 6)
        .max(bounds.top - y);
    (left_offset, top_offset)
}
