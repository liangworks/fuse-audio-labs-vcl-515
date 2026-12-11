//! Windows registry read helpers for Fuse Audio Labs Vcl 515.

pub const APP_KEY: &str = "Software\\Fuse\\Fuse Audio Labs Vcl 515";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fuse Audio Labs Vcl 515";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fuse Audio Labs Vcl 515") },
        RegValue { name: "Version",     value: String::from("v1.7.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fuse Audio Labs Vcl 515") },
        RegValue { name: "Publisher",       value: String::from("Fuse") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fuse Audio Labs Vcl 515\\uninstall.exe\"") },
    ]
}
