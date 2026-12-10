//! Windows registry read helpers for Httpie Desktop.

pub const APP_KEY: &str = "Software\\Httpie\\Httpie Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Httpie Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Httpie Desktop") },
        RegValue { name: "Version",     value: String::from("v2.1.20") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Httpie Desktop") },
        RegValue { name: "Publisher",       value: String::from("Httpie") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Httpie Desktop\\uninstall.exe\"") },
    ]
}
