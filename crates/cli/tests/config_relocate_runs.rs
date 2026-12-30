// codechi:test zit
use std::{fs, path::{Path, PathBuf}, process::{Command, Stdio}};
use testkit::TestRepo;

fn files(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn visit(root: &Path, dir: &Path, files: &mut Vec<(PathBuf, Vec<u8>)>) {
        if !dir.exists() { return; }
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() { visit(root, &path, files); }
            else { files.push((path.strip_prefix(root).unwrap().into(), fs::read(path).unwrap())); }
        }
    }
    let mut result = Vec::new();
    visit(root, root, &mut result);
    result.sort();
    result
}

const LEGACY: &[u8] = b"# preserved exactly\n[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n";
const EQUAL: &[u8] = b"[merge.union_tables]\n\"jin.toml\" = \"check\"\n";
const DIFFERENT: &[u8] = b"[merge.union_tables]\n\"jin.toml\" = \"other\"\n";

macro_rules! cases {
    ($( $test:ident: ($name:expr, $legacy:expr, $target:expr, $exit:expr, $outcome:expr) ),+ $(,)?) => {
        $(#[test] fn $test() { run_case($name, $legacy, $target, $exit, $outcome); })+
    };
}
cases! {
    config_relocate_missing: ("missing", None, None, 0, "nothing"),
    config_relocate_copy: ("copy", Some(LEGACY), None, 0, "relocated"),
    config_relocate_copies_malformed_legacy_bytes: ("malformed", Some(b"\xff\xfeinvalid TOML\n"), None, 0, "relocated"),
    config_relocate_equal: ("equal", Some(LEGACY), Some(EQUAL), 0, "already-relocated"),
    config_relocate_different: ("different", Some(LEGACY), Some(DIFFERENT), 2, "refused"),
    config_relocate_both_malformed_legacy: ("both-malformed-legacy", Some(b"[merge\n"), Some(EQUAL), 2, "bad-config"),
    config_relocate_both_malformed_target: ("both-malformed-target", Some(LEGACY), Some(b"[merge\n"), 2, "bad-config"),
}

fn run_case(name: &str, legacy: Option<&[u8]>, target: Option<&[u8]>, exit: i32, outcome: &str) {
    let repo = TestRepo::new().unwrap();
    let common = repo.path.join(".git");
    let old = common.join("wuji/config.toml");
    let new = common.join(".code-chi/wuji.toml");
    let former_store = common.join("mortar");
    fs::create_dir_all(&former_store).unwrap();
    fs::write(former_store.join("sentinel"), b"do not migrate").unwrap();
    if let Some(bytes) = legacy {
        fs::create_dir_all(old.parent().unwrap()).unwrap();
        fs::write(&old, bytes).unwrap();
    }
    if let Some(bytes) = target {
        fs::create_dir_all(new.parent().unwrap()).unwrap();
        fs::write(&new, bytes).unwrap();
    }
    let before_old = files(&common.join("wuji"));
    let before_new = files(&common.join(".code-chi"));
    let output = command(&repo.path, &["--json", "config-relocate"]);
    assert_eq!(output.status.code(), Some(exit), "{name}: {output:?}");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["outcome"], outcome, "{name}: {report}");
    let line = report["lines"][0].as_str().unwrap_or_default();
    match name {
        "copy" | "malformed" => assert_eq!(Path::new(line.strip_prefix("copied to ").expect(line)), new, "{name}: {report}"),
        "different" => assert_conflict(line, &new, &old),
        "both-malformed-legacy" => assert_eq!(Path::new(line.split_once(": ").expect(line).0), old, "{name}: {report}"),
        "both-malformed-target" => assert_eq!(Path::new(line.split_once(": ").expect(line).0), new, "{name}: {report}"),
        _ => {}
    }
    assert_eq!(files(&common.join("wuji")), before_old, "{name}: legacy tree");
    assert_eq!(fs::read(former_store.join("sentinel")).unwrap(), b"do not migrate", "{name}: former store");
    if name == "copy" || name == "malformed" {
        assert_eq!(fs::read(&new).unwrap(), legacy.unwrap(), "{name}: exact copy");
    } else {
        assert_eq!(files(&common.join(".code-chi")), before_new, "{name}: target tree");
    }
    assert!(!common.join("wuji/config.json").exists(), "{name}: no init");
}

fn assert_conflict(line: &str, current: &Path, legacy: &Path) {
    let (found_current, found_legacy) = line.split_once(": merge.union_tables differs from ").expect(line);
    assert_eq!(Path::new(found_current), current, "{line}");
    assert_eq!(Path::new(found_legacy), legacy, "{line}");
}

fn command(root: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ccwuji"))
        .current_dir(root).env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", root).env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(args).stdin(Stdio::null()).output().unwrap()
}

macro_rules! caller_cases {
    ($( $test:ident: ($verb:expr, $legacy:expr, $target:expr, $json_duplicate:expr, $exit:expr, $detail:expr) ),+ $(,)?) => {
        $(#[test] fn $test() { caller_case($verb, $legacy, $target, $json_duplicate, $exit, $detail); })+
    };
}

caller_cases! {
    config_relocate_stats_legacy: ("stats", Some(LEGACY), None, false, 0, ""),
    config_relocate_stats_target: ("stats", None, Some(EQUAL), false, 0, ""),
    config_relocate_stats_equal: ("stats", Some(LEGACY), Some(EQUAL), false, 0, ""),
    config_relocate_stats_different: ("stats", Some(LEGACY), Some(DIFFERENT), false, 2, "both"),
    config_relocate_stats_empty_table: ("stats", None, Some(b"[merge.union_tables]\n\"jin.toml\" = \"\"\n"), false, 2, "jin.toml"),
    config_relocate_stats_invalid_path: ("stats", None, Some(b"[merge.union_tables]\n\"../jin.toml\" = \"check\"\n"), false, 2, "../jin.toml"),
    config_relocate_stats_duplicate_legacy: ("stats", Some(LEGACY), None, true, 2, "jin.toml"),
    config_relocate_stats_duplicate_target: ("stats", None, Some(EQUAL), true, 2, "jin.toml"),
    config_relocate_log_legacy: ("log", Some(LEGACY), None, false, 0, ""),
    config_relocate_log_target: ("log", None, Some(EQUAL), false, 0, ""),
    config_relocate_log_equal: ("log", Some(LEGACY), Some(EQUAL), false, 0, ""),
    config_relocate_log_different: ("log", Some(LEGACY), Some(DIFFERENT), false, 2, "both"),
    config_relocate_log_empty_table: ("log", None, Some(b"[merge.union_tables]\n\"jin.toml\" = \"\"\n"), false, 2, "jin.toml"),
    config_relocate_log_invalid_path: ("log", None, Some(b"[merge.union_tables]\n\"../jin.toml\" = \"check\"\n"), false, 2, "../jin.toml"),
    config_relocate_log_duplicate_legacy: ("log", Some(LEGACY), None, true, 2, "jin.toml"),
    config_relocate_log_duplicate_target: ("log", None, Some(EQUAL), true, 2, "jin.toml"),
}

fn caller_case(verb: &str, legacy: Option<&[u8]>, target: Option<&[u8]>, json_duplicate: bool, exit: i32, detail: &str) {
    let repo = TestRepo::new().unwrap();
    let init = command(&repo.path, &[
        "--actor", "harness", "init", "--", "--origin", "main", "--integration", "integration", "--remote", "origin",
    ]);
    assert_eq!(init.status.code(), Some(0), "init: {init:?}");
    let old = repo.path.join(".git/wuji/config.toml");
    let new = repo.path.join(".git/.code-chi/wuji.toml");
    for (path, bytes) in [(&old, legacy), (&new, target)] {
        if let Some(bytes) = bytes {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
    }
    if json_duplicate {
        let path = repo.path.join(".git/wuji/config.json");
        let mut config: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        config["merge"] = serde_json::json!({"union_tables": {"jin.toml": "check"}});
        fs::write(path, serde_json::to_vec(&config).unwrap()).unwrap();
    }
    let output = command(&repo.path, &["--json", verb]);
    assert_eq!(output.status.code(), Some(exit), "{verb}: {output:?}");
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    if detail == "both" {
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_conflict(report["lines"][0].as_str().expect(&text), &new, &old);
    } else if !detail.is_empty() {
        assert!(text.contains(detail), "{verb}: {text}");
    }
    assert_eq!(fs::read(&old).ok().as_deref(), legacy, "{verb}: legacy TOML");
    assert_eq!(fs::read(&new).ok().as_deref(), target, "{verb}: target TOML");
}

#[test]
fn config_relocate_actor_refused() {
    let repo = TestRepo::new().unwrap();
    let output = command(&repo.path, &["--actor", "harness", "config-relocate"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(text.lines().any(|line| line.starts_with("setup verbs ") && line.contains("--actor")), "{text}");
    assert!(!repo.path.join(".git/wuji/config.json").exists());
    assert!(!repo.path.join(".git/.code-chi/wuji.toml").exists());
}
