use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use wuji_types::Formatter;

use super::{Config, FormatterConfig, SnapshotSettings};

pub fn snapshot_settings_for(config: &Config) -> SnapshotSettings {
    let mut excludes: Vec<String> = Vec::new();
    for dir in &config.build_dirs {
        let name = dir.trim_end_matches('/');
        if !name.is_empty() && !excludes.iter().any(|listed| listed == name) {
            excludes.push(name.to_string());
        }
    }
    SnapshotSettings {
        formatter: config.formatter.as_ref().and_then(formatter_for),
        excludes,
        cap_bytes: config.cap_bytes,
    }
}

fn formatter_for(formatter: &FormatterConfig) -> Option<Formatter> {
    let (program, args) = formatter.command.split_first()?;
    Some(Formatter {
        program: PathBuf::from(program),
        args: args.iter().map(OsString::from).collect(),
        timeout: Duration::from_secs(formatter.timeout_seconds),
    })
}
