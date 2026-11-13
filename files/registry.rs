//! Windows registry read helpers for Solidworks Visualize 2026.

pub const APP_KEY: &str = "Software\\Solidworks\\Solidworks Visualize 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Solidworks Visualize 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Solidworks Visualize 2026") },
        RegValue { name: "Version",     value: String::from("v3.0.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Solidworks Visualize 2026") },
        RegValue { name: "Publisher",       value: String::from("Solidworks") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Solidworks Visualize 2026\\uninstall.exe\"") },
    ]
}
