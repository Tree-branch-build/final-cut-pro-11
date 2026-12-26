//! Windows registry read helpers for Final Cut Pro 11.

pub const APP_KEY: &str = "Software\\Final\\Final Cut Pro 11";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Final Cut Pro 11";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Final Cut Pro 11") },
        RegValue { name: "Version",     value: String::from("v3.4.25") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Final Cut Pro 11") },
        RegValue { name: "Publisher",       value: String::from("Final") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Final Cut Pro 11\\uninstall.exe\"") },
    ]
}
