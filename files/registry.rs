//! Windows registry read helpers for Tiddlywiki Portable 5 3.

pub const APP_KEY: &str = "Software\\Tiddlywiki\\Tiddlywiki Portable 5 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tiddlywiki Portable 5 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tiddlywiki Portable 5 3") },
        RegValue { name: "Version",     value: String::from("v2.0.23") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tiddlywiki Portable 5 3") },
        RegValue { name: "Publisher",       value: String::from("Tiddlywiki") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tiddlywiki Portable 5 3\\uninstall.exe\"") },
    ]
}
