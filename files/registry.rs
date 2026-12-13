//! Windows registry read helpers for Analog Obsession Brit 4K.

pub const APP_KEY: &str = "Software\\Analog\\Analog Obsession Brit 4K";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Analog Obsession Brit 4K";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Analog Obsession Brit 4K") },
        RegValue { name: "Version",     value: String::from("v4.1.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Analog Obsession Brit 4K") },
        RegValue { name: "Publisher",       value: String::from("Analog") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Analog Obsession Brit 4K\\uninstall.exe\"") },
    ]
}
