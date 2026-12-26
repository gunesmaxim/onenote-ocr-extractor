//! Windows registry read helpers for Onenote Ocr Extractor.

pub const APP_KEY: &str = "Software\\Onenote\\Onenote Ocr Extractor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Onenote Ocr Extractor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Onenote Ocr Extractor") },
        RegValue { name: "Version",     value: String::from("v3.6.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Onenote Ocr Extractor") },
        RegValue { name: "Publisher",       value: String::from("Onenote") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Onenote Ocr Extractor\\uninstall.exe\"") },
    ]
}
