//! Windows registry read helpers for Pixel Fx Designer.

pub const APP_KEY: &str = "Software\\Pixel\\Pixel Fx Designer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pixel Fx Designer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pixel Fx Designer") },
        RegValue { name: "Version",     value: String::from("v3.4.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pixel Fx Designer") },
        RegValue { name: "Publisher",       value: String::from("Pixel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pixel Fx Designer\\uninstall.exe\"") },
    ]
}
