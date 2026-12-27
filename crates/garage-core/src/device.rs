use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobilePlatform {
    Android,
    Ios,
}

impl MobilePlatform {
    pub fn label(self) -> &'static str {
        match self {
            Self::Android => "android",
            Self::Ios => "ios",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MobileDevice {
    pub platform: MobilePlatform,
    pub id: String,
    pub name: String,
}

fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn android_devices() -> Vec<MobileDevice> {
    let Some(output) = command_output("adb", &["devices"]) else {
        return Vec::new();
    };
    output
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let id = parts.next()?;
            (parts.next() == Some("device")).then(|| MobileDevice {
                platform: MobilePlatform::Android,
                id: id.to_string(),
                name: id.to_string(),
            })
        })
        .collect()
}

pub fn ios_devices() -> Vec<MobileDevice> {
    let Some(output) = command_output("xcrun", &["devicectl", "list", "devices"]) else {
        return Vec::new();
    };
    output
        .lines()
        .filter(|line| line.contains("available") || line.contains("connected"))
        .filter_map(|line| {
            let columns = line.split_whitespace().collect::<Vec<_>>();
            let id = columns
                .iter()
                .find(|part| part.len() >= 8 && part.chars().any(|ch| ch == '-'))?;
            let name = columns.first().unwrap_or(id).to_string();
            (!name.eq_ignore_ascii_case("devices")).then(|| MobileDevice {
                platform: MobilePlatform::Ios,
                id: id.to_string(),
                name,
            })
        })
        .collect()
}

pub fn connected_devices() -> Vec<MobileDevice> {
    let mut devices = android_devices();
    devices.extend(ios_devices());
    devices
}
