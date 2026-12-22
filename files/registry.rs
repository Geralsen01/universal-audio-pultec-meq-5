//! Windows registry read helpers for Universal Audio Pultec Meq 5.

pub const APP_KEY: &str = "Software\\Universal\\Universal Audio Pultec Meq 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Universal Audio Pultec Meq 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Universal Audio Pultec Meq 5") },
        RegValue { name: "Version",     value: String::from("v2.8.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Universal Audio Pultec Meq 5") },
        RegValue { name: "Publisher",       value: String::from("Universal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Universal Audio Pultec Meq 5\\uninstall.exe\"") },
    ]
}
