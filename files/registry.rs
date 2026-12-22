//! Windows registry read helpers for Google Genkit.

pub const APP_KEY: &str = "Software\\Google\\Google Genkit";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Google Genkit";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Google Genkit") },
        RegValue { name: "Version",     value: String::from("v4.3.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Google Genkit") },
        RegValue { name: "Publisher",       value: String::from("Google") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Google Genkit\\uninstall.exe\"") },
    ]
}
