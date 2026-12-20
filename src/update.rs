use super::*;
use std::{
    os::windows::process::CommandExt,
    process::{Command, Stdio},
};
const API: &str = "repos/voidksa/Loaderly-Color/releases/latest";
fn version(s: &str) -> Option<[u32; 3]> {
    let mut parts = s.trim().trim_start_matches('v').split('.');
    let v = [
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next().unwrap_or("0").parse().ok()?,
    ];
    parts.next().is_none().then_some(v)
}

#[derive(Debug, PartialEq)]
pub enum Status {
    Idle,
    Checking,
    Available(String),
    Current,
    Failed,
}

impl Status {
    pub fn label(&self) -> &str {
        match self {
            Self::Idle => "Check for updates",
            Self::Checking => "Checking...",
            Self::Available(label) => label,
            Self::Current => "Up to date. Check again",
            Self::Failed => "Check failed. Retry",
        }
    }
}

fn query() -> Option<Status> {
    let exe = std::path::PathBuf::from(std::env::var_os("SystemRoot")?).join(r"System32\curl.exe");
    let mut request = Command::new(exe);
    request.args([
        "-q",
        "-fsS",
        "--max-time",
        "10",
        "-A",
        "Loaderly-Color",
        &format!("https://api.github.com/{API}"),
    ]);
    let response = request
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !response.status.success() {
        return None;
    }
    release_status(&response.stdout)
}

fn release_status(bytes: &[u8]) -> Option<Status> {
    #[derive(serde::Deserialize)]
    struct Release {
        tag_name: String,
    }
    let release: Release = serde_json::from_slice(bytes).ok()?;
    let tag = &release.tag_name;
    Some(if version(tag)? > version(env!("CARGO_PKG_VERSION"))? {
        Status::Available(format!("Update available: {tag}"))
    } else {
        Status::Current
    })
}

pub fn start(sender: Proxy) {
    thread::spawn(move || {
        sender
            .send_event(AppEvent::Release(query().unwrap_or(Status::Failed)))
            .ok();
    });
}

pub unsafe fn notify(h: HWND, label: &str) {
    use windows_sys::Win32::UI::Shell::*;
    let mut n = NOTIFYICONDATAW::default();
    n.cbSize = std::mem::size_of_val(&n) as _;
    n.hWnd = h;
    n.uID = 1;
    n.uFlags = NIF_INFO;
    for (a, b) in n
        .szInfoTitle
        .iter_mut()
        .zip("Loaderly Color".encode_utf16())
    {
        *a = b
    }
    for (a, b) in n
        .szInfo
        .iter_mut()
        .take(250)
        .zip(format!("{label}. Open Settings to view the release.").encode_utf16())
    {
        *a = b
    }
    Shell_NotifyIconW(NIM_MODIFY, &n);
}

#[test]
fn versions() {
    assert_eq!(version("v1.0"), version("1.0.0"));
    assert!(version("v1.10") > version("1.9"));
    assert!(version("v1.1") > version("1.0.0"));
    assert!(version("v1.1-beta").is_none());
}

#[test]
#[ignore]
fn live() {
    let result = query();
    println!("Latest: {:?}", result);
    assert!(result.is_some())
}

#[test]
fn rejects_missing_or_invalid_release_tags() {
    assert_eq!(release_status(b"{}"), None);
    assert_eq!(release_status(br#"{"tag_name":"invalid"}"#), None);
    assert!(matches!(
        release_status(br#"{"tag_name":"v999.1"}"#),
        Some(Status::Available(_))
    ));
}
