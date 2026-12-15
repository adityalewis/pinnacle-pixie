//! Windows registry read helpers for Pinnacle Pixie.

pub const APP_KEY: &str = "Software\\Pinnacle\\Pinnacle Pixie";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pinnacle Pixie";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pinnacle Pixie") },
        RegValue { name: "Version",     value: String::from("v4.9.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pinnacle Pixie") },
        RegValue { name: "Publisher",       value: String::from("Pinnacle") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pinnacle Pixie\\uninstall.exe\"") },
    ]
}
