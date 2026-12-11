//! Windows registry read helpers for Chaos Vray 6 For 3Ds Max.

pub const APP_KEY: &str = "Software\\Chaos\\Chaos Vray 6 For 3Ds Max";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chaos Vray 6 For 3Ds Max";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chaos Vray 6 For 3Ds Max") },
        RegValue { name: "Version",     value: String::from("v1.5.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chaos Vray 6 For 3Ds Max") },
        RegValue { name: "Publisher",       value: String::from("Chaos") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chaos Vray 6 For 3Ds Max\\uninstall.exe\"") },
    ]
}
