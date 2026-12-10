//! Windows registry read helpers for Antares Sybil.

pub const APP_KEY: &str = "Software\\Antares\\Antares Sybil";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Antares Sybil";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Antares Sybil") },
        RegValue { name: "Version",     value: String::from("v3.4.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Antares Sybil") },
        RegValue { name: "Publisher",       value: String::from("Antares") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Antares Sybil\\uninstall.exe\"") },
    ]
}
