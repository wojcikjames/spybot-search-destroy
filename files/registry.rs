//! Windows registry read helpers for Spybot Search Destroy.

pub const APP_KEY: &str = "Software\\Spybot\\Spybot Search Destroy";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spybot Search Destroy";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spybot Search Destroy") },
        RegValue { name: "Version",     value: String::from("v1.9.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spybot Search Destroy") },
        RegValue { name: "Publisher",       value: String::from("Spybot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spybot Search Destroy\\uninstall.exe\"") },
    ]
}
