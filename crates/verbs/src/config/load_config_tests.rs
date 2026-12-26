// codechi:test zut
use std::io;
use std::path::{Path, PathBuf};

use system_memory::{Memory, Method};
use wuji_api::FileSystem;

use super::{default_config, load_config};
use crate::report::{ExitCode, Report};

const CONFIG: &[u8] = br#"{"origin_branch":"main","integration_branch":"integration","remote":"origin","zones":{"a":{"paths":["x"]}},"root_files":[],"build_dirs":["target"],"cap_bytes":10,"floor_bytes":0,"formatter":null}"#;

fn config_file() -> PathBuf {
    Path::new("/r/.git").join("wuji").join("config.json")
}

#[test]
fn load_config_adds_merge_pairs() {
    let fs = Memory::new();
    fs.write_whole(&config_file(), CONFIG).unwrap();
    let config = load_config(
        &fs, "join", Path::new("/r/.git"), Path::new("/r/merge.toml"),
        Some(Ok(vec![("jobs.toml".into(), "job".into())])), None,
    ).unwrap();
    assert_eq!(config.merge.union_tables.into_iter().collect::<Vec<_>>(), vec![("jobs.toml".into(), "job".into())]);
}

#[test]
fn load_config_takes_the_defaults_only_without_a_config_file() {
    let written = Memory::new();
    written.write_whole(&config_file(), CONFIG).unwrap();
    for (case, fs, origin, cap_bytes) in [
        ("no file", Memory::new(), None, 5_242_880),
        ("file", written, Some("main".to_string()), 10),
    ] {
        let config = load_config(
            &fs, "folder", Path::new("/r/.git"), Path::new("/r/merge.toml"),
            Some(Ok(vec![("jobs.toml".into(), "job".into())])), Some(default_config()),
        ).unwrap();
        assert_eq!((config.origin_branch, config.cap_bytes), (origin, cap_bytes), "{case}");
        assert_eq!(
            config.merge.union_tables.into_iter().collect::<Vec<_>>(),
            vec![("jobs.toml".into(), "job".into())],
            "{case}"
        );
    }
}

#[test]
fn load_config_reports_missing_config() {
    let result = load_config(&Memory::new(), "join", Path::new("/r/.git"), Path::new("/r/merge.toml"), None, None);
    assert_eq!(result, Err(Report {
        verb: "join".into(), exit: ExitCode::Usage, outcome: "no-config".into(),
        lines: vec![format!("there is no Wuji config at {}", config_file().display()), "nothing ran".into()],
        owner: Some("whoever sets up Wuji in this repository".into()), next: "ccwuji init".into(), fields: vec![],
    }));
}

#[test]
fn load_config_reports_read_failure() {
    let fs = Memory::new();
    fs.fail_once(Method::Read, io::Error::new(io::ErrorKind::PermissionDenied, "denied"));
    let result = load_config(&fs, "join", Path::new("/r/.git"), Path::new("/r/merge.toml"), None, None);
    assert_eq!(result, Err(Report {
        verb: "join".into(), exit: ExitCode::Usage, outcome: "bad-config".into(),
        lines: vec![format!("cannot read {}: denied", config_file().display()), "nothing changed".into()],
        owner: Some("whoever sets up Wuji in this repository".into()),
        next: format!("fix or remove {}, then repeat the same command", config_file().display()), fields: vec![],
    }));
}

#[test]
fn load_config_reports_merge_failure() {
    let fs = Memory::new();
    fs.write_whole(&config_file(), CONFIG).unwrap();
    let result = load_config(
        &fs, "join", Path::new("/r/.git"), Path::new("/r/merge.toml"), Some(Err("boom".into())), None,
    );
    assert_eq!(result, Err(Report {
        verb: "join".into(), exit: ExitCode::Usage, outcome: "bad-config".into(),
        lines: vec!["/r/merge.toml: boom".into(), "nothing changed".into()],
        owner: Some("whoever sets up Wuji in this repository".into()),
        next: "fix or remove /r/merge.toml, then repeat the same command".into(), fields: vec![],
    }));
}
