//! Windows registry read helpers for Waves Cla Epic.

pub const APP_KEY: &str = "Software\\Waves\\Waves Cla Epic";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Cla Epic";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Cla Epic") },
        RegValue { name: "Version",     value: String::from("v2.3.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Cla Epic") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Cla Epic\\uninstall.exe\"") },
    ]
}
