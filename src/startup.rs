use std::os::windows::process::CommandExt;
use std::process::Command;

const REG_PATH: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const APP_NAME: &str = "RustyBear";
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Checks whether Rusty Bear is currently registered to launch at Windows startup.
pub fn is_startup_enabled() -> bool {
    Command::new("reg")
        .args(["query", REG_PATH, "/v", APP_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

/// Enables or disables launching Rusty Bear at Windows startup (no Admin required).
pub fn set_startup_enabled(enable: bool) -> Result<(), String> {
    if enable {
        let exe_path = std::env::current_exe()
            .map_err(|e| format!("failed to get exe path: {e}"))?;
        let value = format!("\"{}\"", exe_path.display());

        let status = Command::new("reg")
            .args([
                "add",
                REG_PATH,
                "/v",
                APP_NAME,
                "/t",
                "REG_SZ",
                "/d",
                &value,
                "/f",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("failed to run reg add: {e}"))?;

        if status.success() {
            Ok(())
        } else {
            Err("reg add failed".into())
        }
    } else {
        let status = Command::new("reg")
            .args(["delete", REG_PATH, "/v", APP_NAME, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("failed to run reg delete: {e}"))?;

        if status.success() {
            Ok(())
        } else {
            Err("reg delete failed".into())
        }
    }
}

/// Toggles the startup setting and returns the new state.
pub fn toggle_startup() -> bool {
    let new_state = !is_startup_enabled();
    let _ = set_startup_enabled(new_state);
    new_state
}
