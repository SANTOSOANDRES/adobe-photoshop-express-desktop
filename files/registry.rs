//! Windows registry read helpers for Adobe Photoshop Express Desktop.

pub const APP_KEY: &str = "Software\\Adobe\\Adobe Photoshop Express Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Adobe Photoshop Express Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Adobe Photoshop Express Desktop") },
        RegValue { name: "Version",     value: String::from("v1.6.2") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Adobe Photoshop Express Desktop") },
        RegValue { name: "Publisher",       value: String::from("Adobe") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Adobe Photoshop Express Desktop\\uninstall.exe\"") },
    ]
}
