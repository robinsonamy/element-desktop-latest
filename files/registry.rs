//! Windows registry read helpers for Element Desktop Latest.

pub const APP_KEY: &str = "Software\\Element\\Element Desktop Latest";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Element Desktop Latest";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Element Desktop Latest") },
        RegValue { name: "Version",     value: String::from("v2.6.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Element Desktop Latest") },
        RegValue { name: "Publisher",       value: String::from("Element") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Element Desktop Latest\\uninstall.exe\"") },
    ]
}
