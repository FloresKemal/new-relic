//! Windows registry read helpers for New Relic.

pub const APP_KEY: &str = "Software\\New\\New Relic";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\New Relic";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\New Relic") },
        RegValue { name: "Version",     value: String::from("v3.0.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("New Relic") },
        RegValue { name: "Publisher",       value: String::from("New") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\New Relic\\uninstall.exe\"") },
    ]
}
