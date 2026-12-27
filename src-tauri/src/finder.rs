//! Whether macOS has our Finder extension, and turning it on.

use serde::Serialize;
use std::{process::Command, thread::sleep, time::Duration};

const EXTENSION_ID: &str = "local.rightsmith.finder";

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ExtensionStatus {
    On,
    Off,
    /// Not registered, for example when running from `tauri dev`.
    Missing,
}

pub fn status() -> ExtensionStatus {
    Command::new("/usr/bin/pluginkit")
        .args(["-m", "-i", EXTENSION_ID])
        .output()
        .map(|out| parse_status(&String::from_utf8_lossy(&out.stdout)))
        .unwrap_or(ExtensionStatus::Missing)
}

fn parse_status(listing: &str) -> ExtensionStatus {
    match listing.lines().find(|line| line.contains(EXTENSION_ID)) {
        Some(line) if line.trim_start().starts_with('+') => ExtensionStatus::On,
        Some(_) => ExtensionStatus::Off,
        None => ExtensionStatus::Missing,
    }
}

/// Turns the extension on and reports what macOS made of it.
pub fn enable() -> Result<ExtensionStatus, String> {
    if status() == ExtensionStatus::Missing {
        if let Some(extension) = bundled_extension() {
            run("/usr/bin/pluginkit", &["-a", &extension])?;
        }
    }
    run("/usr/bin/pluginkit", &["-e", "use", "-i", EXTENSION_ID])?;
    // pluginkit returns before the change shows up in its own listing.
    for _ in 0..20 {
        if status() == ExtensionStatus::On {
            return Ok(ExtensionStatus::On);
        }
        sleep(Duration::from_millis(150));
    }
    Ok(status())
}

pub fn open_settings() -> Result<(), String> {
    run("/usr/bin/open", &["x-apple.systempreferences:com.apple.LoginItems-Settings.extension"])
}

fn bundled_extension() -> Option<String> {
    let executable = std::env::current_exe().ok()?;
    let extension = executable.parent()?.parent()?.join("PlugIns/FinderExtension.appex");
    extension.exists().then(|| extension.to_string_lossy().into_owned())
}

fn run(program: &str, args: &[&str]) -> Result<(), String> {
    let output = Command::new(program).args(args).output().map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_pluginkit_output() {
        assert_eq!(parse_status("+    local.rightsmith.finder(0.1.0)\n"), ExtensionStatus::On);
        assert_eq!(parse_status("-    local.rightsmith.finder(0.1.0)\n"), ExtensionStatus::Off);
        assert_eq!(parse_status("     local.rightsmith.finder(0.1.0)\n"), ExtensionStatus::Off);
        assert_eq!(parse_status("  (no matches)\n"), ExtensionStatus::Missing);
    }
}
