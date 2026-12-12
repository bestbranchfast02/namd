//! Windows registry read helpers for Namd.

pub const APP_KEY: &str = "Software\\Namd\\Namd";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Namd";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Namd") },
        RegValue { name: "Version",     value: String::from("v1.4.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Namd") },
        RegValue { name: "Publisher",       value: String::from("Namd") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Namd\\uninstall.exe\"") },
    ]
}
