//! Windows registry read helpers for Ansys Electronics 2026.

pub const APP_KEY: &str = "Software\\Ansys\\Ansys Electronics 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ansys Electronics 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ansys Electronics 2026") },
        RegValue { name: "Version",     value: String::from("v1.0.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ansys Electronics 2026") },
        RegValue { name: "Publisher",       value: String::from("Ansys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ansys Electronics 2026\\uninstall.exe\"") },
    ]
}
