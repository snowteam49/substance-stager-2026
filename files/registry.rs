//! Windows registry read helpers for Substance Stager 2026.

pub const APP_KEY: &str = "Software\\Substance\\Substance Stager 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Substance Stager 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Substance Stager 2026") },
        RegValue { name: "Version",     value: String::from("v2.1.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Substance Stager 2026") },
        RegValue { name: "Publisher",       value: String::from("Substance") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Substance Stager 2026\\uninstall.exe\"") },
    ]
}
