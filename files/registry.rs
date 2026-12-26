//! Windows registry read helpers for Font Wrangler Mac Pro.

pub const APP_KEY: &str = "Software\\Font\\Font Wrangler Mac Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Font Wrangler Mac Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Font Wrangler Mac Pro") },
        RegValue { name: "Version",     value: String::from("v1.3.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Font Wrangler Mac Pro") },
        RegValue { name: "Publisher",       value: String::from("Font") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Font Wrangler Mac Pro\\uninstall.exe\"") },
    ]
}
