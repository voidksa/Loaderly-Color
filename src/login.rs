use winreg::{enums::*, RegKey};
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "Loaderly Color";
fn startup_command() -> std::io::Result<String> {
    Ok(command_for(&std::env::current_exe()?))
}

pub fn enabled() -> bool {
    let value = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(RUN)
        .and_then(|run_key| run_key.get_value::<String, _>(NAME));
    matches!((value, startup_command()), (Ok(actual), Ok(expected)) if actual.eq_ignore_ascii_case(&expected))
}

pub fn set(enabled_at_login: bool) -> std::io::Result<()> {
    let run_key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN, KEY_SET_VALUE)?;
    if enabled_at_login {
        run_key.set_value(NAME, &startup_command()?)
    } else if enabled() {
        run_key.delete_value(NAME)
    } else {
        Ok(())
    }
}

fn command_for(path: &std::path::Path) -> String {
    format!("\"{}\" --background", path.display())
}

#[test]
fn quotes_paths_with_spaces() {
    assert_eq!(
        command_for(std::path::Path::new("Color App.exe")),
        "\"Color App.exe\" --background"
    );
}
