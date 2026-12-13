//! Windows registry read helpers for Performance Samples Fluid Strings.

pub const APP_KEY: &str = "Software\\Performance\\Performance Samples Fluid Strings";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Performance Samples Fluid Strings";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Performance Samples Fluid Strings") },
        RegValue { name: "Version",     value: String::from("v4.6.5") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Performance Samples Fluid Strings") },
        RegValue { name: "Publisher",       value: String::from("Performance") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Performance Samples Fluid Strings\\uninstall.exe\"") },
    ]
}
