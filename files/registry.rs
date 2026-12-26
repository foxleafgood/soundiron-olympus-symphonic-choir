//! Windows registry read helpers for Soundiron Olympus Symphonic Choir.

pub const APP_KEY: &str = "Software\\Soundiron\\Soundiron Olympus Symphonic Choir";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundiron Olympus Symphonic Choir";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundiron Olympus Symphonic Choir") },
        RegValue { name: "Version",     value: String::from("v2.0.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundiron Olympus Symphonic Choir") },
        RegValue { name: "Publisher",       value: String::from("Soundiron") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundiron Olympus Symphonic Choir\\uninstall.exe\"") },
    ]
}
