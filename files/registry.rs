//! Windows registry read helpers for Vital Synth Pro.

pub const APP_KEY: &str = "Software\\Vital\\Vital Synth Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vital Synth Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vital Synth Pro") },
        RegValue { name: "Version",     value: String::from("v4.3.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vital Synth Pro") },
        RegValue { name: "Publisher",       value: String::from("Vital") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vital Synth Pro\\uninstall.exe\"") },
    ]
}
