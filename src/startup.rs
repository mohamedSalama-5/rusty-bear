use std::io::ErrorKind;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};
use winreg::RegKey;

const REG_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APP_NAME: &str = "RustyBear";

/// Checks whether Rusty Bear is registered to launch at Windows startup.
pub fn is_startup_enabled() -> Result<bool, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let key = match hkcu.open_subkey_with_flags(REG_PATH, KEY_READ) {
        Ok(key) => key,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(false),
        Err(err) => return Err(format!("failed to open startup registry key: {err}")),
    };

    match key.get_value::<String, _>(APP_NAME) {
        Ok(_) => Ok(true),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
        Err(err) => Err(format!("failed to read startup registry value: {err}")),
    }
}

/// Enables or disables launching Rusty Bear at Windows startup.
pub fn set_startup_enabled(enable: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    if enable {
        let (key, _) = hkcu
            .create_subkey(REG_PATH)
            .map_err(|err| format!("failed to create startup registry key: {err}"))?;

        let exe_path = std::env::current_exe()
            .map_err(|err| format!("failed to get executable path: {err}"))?;

        let value = format!("\"{}\"", exe_path.display());

        key.set_value(APP_NAME, &value)
            .map_err(|err| format!("failed to set startup registry value: {err}"))
    } else {
        let key = match hkcu.open_subkey_with_flags(REG_PATH, KEY_SET_VALUE) {
            Ok(key) => key,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
            Err(err) => return Err(format!("failed to open startup registry key: {err}")),
        };

        match key.delete_value(APP_NAME) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
            Err(err) => Err(format!("failed to delete startup registry value: {err}")),
        }
    }
}

/// Toggles startup registration and returns the resulting state.
pub fn toggle_startup() -> Result<bool, String> {
    let new_state = !is_startup_enabled()?;
    set_startup_enabled(new_state)?;
    Ok(new_state)
}