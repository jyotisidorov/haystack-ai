//! Windows registry read helpers for Haystack Ai.

pub const APP_KEY: &str = "Software\\Haystack\\Haystack Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Haystack Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Haystack Ai") },
        RegValue { name: "Version",     value: String::from("v2.9.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Haystack Ai") },
        RegValue { name: "Publisher",       value: String::from("Haystack") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Haystack Ai\\uninstall.exe\"") },
    ]
}
