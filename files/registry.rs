//! Windows registry read helpers for Synopsys Vcs.

pub const APP_KEY: &str = "Software\\Synopsys\\Synopsys Vcs";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Synopsys Vcs";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Synopsys Vcs") },
        RegValue { name: "Version",     value: String::from("v4.3.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Synopsys Vcs") },
        RegValue { name: "Publisher",       value: String::from("Synopsys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Synopsys Vcs\\uninstall.exe\"") },
    ]
}
