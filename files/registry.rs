//! Windows registry read helpers for Overture.

pub const APP_KEY: &str = "Software\\Overture\\Overture";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Overture";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Overture") },
        RegValue { name: "Version",     value: String::from("v4.8.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Overture") },
        RegValue { name: "Publisher",       value: String::from("Overture") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Overture\\uninstall.exe\"") },
    ]
}
