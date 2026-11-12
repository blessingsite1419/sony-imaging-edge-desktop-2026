//! Windows registry read helpers for Sony Imaging Edge Desktop 2026.

pub const APP_KEY: &str = "Software\\Sony\\Sony Imaging Edge Desktop 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sony Imaging Edge Desktop 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sony Imaging Edge Desktop 2026") },
        RegValue { name: "Version",     value: String::from("v4.6.20") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sony Imaging Edge Desktop 2026") },
        RegValue { name: "Publisher",       value: String::from("Sony") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sony Imaging Edge Desktop 2026\\uninstall.exe\"") },
    ]
}
