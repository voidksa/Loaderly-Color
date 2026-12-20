use std::sync::OnceLock;
use windows_sys::{
    core::{w, PCWSTR},
    Win32::Graphics::Gdi::AddFontMemResourceEx,
};

pub fn face(weight: i32) -> PCWSTR {
    static REGISTERED: OnceLock<[bool; 4]> = OnceLock::new();
    let available = REGISTERED.get_or_init(|| {
        [
            register(include_bytes!("../assets/Inter-400.ttf")),
            register(include_bytes!("../assets/Inter-500.ttf")),
            register(include_bytes!("../assets/Inter-600.ttf")),
            register(include_bytes!("../assets/Inter-700.ttf")),
        ]
    });
    match weight {
        400 if available[0] => w!("Inter LC 400"),
        500 if available[1] => w!("Inter LC 500"),
        600 if available[2] => w!("Inter LC 600"),
        700 if available[3] => w!("Inter LC 700"),
        _ => w!("Segoe UI"),
    }
}

fn register(bytes: &'static [u8]) -> bool {
    let mut count = 0;
    let handle = unsafe {
        AddFontMemResourceEx(
            bytes.as_ptr().cast(),
            bytes.len() as u32,
            std::ptr::null(),
            &raw mut count,
        )
    };
    !handle.is_null() && count > 0
}

#[test]
fn windows_selects_all_embedded_weights() {
    use windows_sys::Win32::Graphics::Gdi::*;
    unsafe {
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        assert!(!dc.is_null());
        for weight in [400, 500, 600, 700] {
            let font = CreateFontW(-14, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 4, 0, face(weight));
            let previous = SelectObject(dc, font);
            let mut buffer = [0u16; 64];
            let length = GetTextFaceW(dc, buffer.len() as i32, buffer.as_mut_ptr());
            SelectObject(dc, previous);
            DeleteObject(font);
            assert!(length > 0);
            let actual = String::from_utf16_lossy(&buffer);
            assert_eq!(actual.trim_end_matches('\0'), format!("Inter LC {weight}"));
        }
        DeleteDC(dc);
    }
}
