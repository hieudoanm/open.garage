use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::error::{GarageError, Result};
use crate::model::Asset;

pub fn garage_home() -> PathBuf {
    std::env::var_os("GARAGE_HOME")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".open.garage")))
        .unwrap_or_else(|| PathBuf::from(".open.garage"))
}

pub fn download_dir() -> PathBuf {
    std::env::var_os("GARAGE_DOWNLOAD_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| garage_home().join("downloads"))
}

fn safe_name(label: &str) -> String {
    label
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

pub fn download_path(root: &Path, asset: &Asset) -> PathBuf {
    root.join(&asset.app).join(safe_name(&asset.label))
}

pub fn download_asset(
    asset: &Asset,
    root: &Path,
    mut progress: impl FnMut(u64, u64),
) -> Result<PathBuf> {
    let destination = download_path(root, asset);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    if destination.is_file() && fs::metadata(&destination)?.len() == asset.size {
        progress(asset.size, asset.size);
        return Ok(destination);
    }

    let partial = destination.with_extension("part");
    let response = ureq::get(&asset.url)
        .header("User-Agent", "open-garage/0.1")
        .call()?;
    let total = response
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(asset.size);
    let mut reader = response.into_body().into_reader();
    let mut writer = File::create(&partial)?;
    let mut buffer = [0_u8; 128 * 1024];
    let mut downloaded = 0_u64;
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        writer.write_all(&buffer[..count])?;
        downloaded += count as u64;
        progress(downloaded, total);
    }
    writer.flush()?;
    if asset.size > 0 && downloaded != asset.size {
        let _ = fs::remove_file(&partial);
        return Err(GarageError::SizeMismatch {
            label: asset.label.clone(),
            expected: asset.size,
            actual: downloaded,
        });
    }
    fs::rename(&partial, &destination)?;
    Ok(destination)
}
