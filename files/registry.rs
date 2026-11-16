//! Windows registry read helpers for Kandji Business.

pub const APP_KEY: &str = "Software\\Kandji\\Kandji Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kandji Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Kandji Business") },
        RegValue { name: "Version",     value: String::from("v2.6.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Kandji Business") },
        RegValue { name: "Publisher",       value: String::from("Kandji") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Kandji Business\\uninstall.exe\"") },
    ]
}
