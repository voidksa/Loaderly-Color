use super::*;
use windows_sys::Win32::System::Memory::*;
const CF_UNICODETEXT: u32 = 13;
#[cfg(test)]
#[allow(non_snake_case)]
mod sandbox {
    use super::*;
    pub unsafe fn OpenClipboard(_: HWND) -> i32 {
        1
    }

    pub unsafe fn EmptyClipboard() -> i32 {
        1
    }

    pub unsafe fn CloseClipboard() -> i32 {
        1
    }

    pub unsafe fn SetClipboardData(kind: u32, allocation: HANDLE) -> HANDLE {
        assert_eq!(kind, CF_UNICODETEXT);
        let ptr = GlobalLock(allocation) as *const u16;
        assert!(!ptr.is_null());
        assert!(GlobalSize(allocation) >= 16);
        let actual = String::from_utf16(std::slice::from_raw_parts(ptr, 8)).unwrap();
        GlobalUnlock(allocation);
        GlobalFree(allocation);
        assert_eq!(actual, "#F90300\0");
        println!("Isolated clipboard sink: CF_UNICODETEXT #F90300 + NUL");
        1 as _
    }
}

pub unsafe fn copy(owner: HWND, value: &str) -> bool {
    #[cfg(test)]
    use sandbox::*;
    #[cfg(not(test))]
    use windows_sys::Win32::System::DataExchange::*;
    let encoded: Vec<u16> = value.encode_utf16().chain([0]).collect();
    let allocation = GlobalAlloc(GMEM_MOVEABLE, std::mem::size_of_val(encoded.as_slice()));
    if allocation.is_null() {
        return false;
    }
    let destination = GlobalLock(allocation) as *mut u16;
    if destination.is_null() {
        GlobalFree(allocation);
        return false;
    }
    std::ptr::copy_nonoverlapping(encoded.as_ptr(), destination, encoded.len());
    GlobalUnlock(allocation);
    const ATTEMPTS: usize = 6;
    for _ in 0..ATTEMPTS {
        if OpenClipboard(owner) != 0 {
            let ok =
                EmptyClipboard() != 0 && !SetClipboardData(CF_UNICODETEXT, allocation).is_null();
            CloseClipboard();
            if !ok {
                GlobalFree(allocation);
            }
            return ok;
        }
        thread::sleep(std::time::Duration::from_millis(12));
    }
    GlobalFree(allocation);
    false
}

#[test]
fn copies_terminated_unicode_hex() {
    unsafe {
        assert!(copy(nil(), "#F90300"));
    }
}
