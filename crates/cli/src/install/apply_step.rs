use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use wuji_api::FileSystem;
use wuji_system::System;

use super::{fresh_temp, InstallStep};

pub fn apply_step(step: &InstallStep, token: &mut dyn FnMut() -> u64) -> Result<(), String> {
    let (verb, path) = match step {
        InstallStep::PlaceBinary { to, .. } => ("place", to),
        InstallStep::WriteSkill { path, .. } => ("write", path),
    };
    place_or_write(step, token).map_err(|error| format!("cannot {verb} {}: {error}", path.display()))
}

fn place_or_write(step: &InstallStep, token: &mut dyn FnMut() -> u64) -> io::Result<()> {
    match step {
        InstallStep::PlaceBinary { from, to } => System.write_whole_executable(to, &fs::read(from)?),
        InstallStep::WriteSkill { path, text } => replace(path, text, token),
    }
}

fn replace(path: &Path, text: &str, token: &mut dyn FnMut() -> u64) -> io::Result<()> {
    let (temp, mut file) = fresh_temp(path, token, &mut |temp| new_file(temp, 0o666))?;
    let written = file.write_all(text.as_bytes()).and_then(|()| fs::rename(&temp, path));
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
    written
}

#[cfg(unix)]
fn new_file(temp: &Path, mode: u32) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new().write(true).create_new(true).mode(mode).open(temp)
}

#[cfg(not(unix))]
fn new_file(temp: &Path, _mode: u32) -> io::Result<File> {
    fs::OpenOptions::new().write(true).create_new(true).open(temp)
}
