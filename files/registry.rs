//! Windows registry read helpers for Gamemaker Enterprise.

pub const APP_KEY: &str = "Software\\Gamemaker\\Gamemaker Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gamemaker Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gamemaker Enterprise") },
        RegValue { name: "Version",     value: String::from("v1.9.9") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gamemaker Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Gamemaker") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gamemaker Enterprise\\uninstall.exe\"") },
    ]
}
