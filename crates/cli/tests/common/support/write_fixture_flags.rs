use std::{path::Path, process::{Command, Stdio}};
use super::{Config, OwnDir, ChildEnv};
use crate::json::check;

pub fn write_fixture_flags(root: &Path, config: &Config, flags: &[&str]) -> Result<(), String> {
    let mut words = vec!["--json".to_string(), "--actor".into(), "validation-config".into(), "init".into(), "--".into(), "--replace".into()];
    for (flag, value) in [
        ("--origin", config.origin_branch.clone()), ("--integration", config.integration_branch.clone()),
        ("--remote", config.remote.clone()), ("--cap-bytes", config.cap_bytes.to_string()),
        ("--floor-bytes", config.floor_bytes.to_string()),
    ] { words.extend([flag.to_string(), value]); }
    for (zone, paths) in &config.zones {
        words.extend(["--zone".into(), format!("{zone}={}", paths.paths.join(","))]);
    }
    for (flag, values) in [("--root-file", &config.root_files), ("--build-dir", &config.build_dirs)] {
        for value in values { words.extend([flag.to_string(), value.clone()]); }
    }
    if let Some(formatter) = &config.formatter {
        for word in &formatter.command { words.extend(["--formatter".into(), word.clone()]); }
        words.extend(["--formatter-timeout".into(), formatter.timeout_seconds.to_string()]);
    }
    words.extend(flags.iter().map(|word| word.to_string()));
    let tmp = OwnDir::new();
    let output = Command::new(env!("CARGO_BIN_EXE_ccwuji")).current_dir(root).env_clear().envs(ChildEnv)
        .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", root).env("USERPROFILE", root).env("TMPDIR", &tmp.0)
        .env("TMP", &tmp.0).env("TEMP", &tmp.0)
        .env("CODETEAM_SESSION", "harness").stdin(Stdio::null()).args(&words).output()
        .map_err(|error| format!("init fixture: {error}"))?;
    if !output.status.success() { return Err(format!("init fixture failed: {output:?}")); }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let outcome = ["written", "already-done", "replaced"].into_iter()
        .find(|name| stdout.contains(&format!("\"outcome\":\"{name}\"")))
        .ok_or_else(|| format!("unexpected init fixture reply: {output:?}"))?;
    check(output, "init", 0, outcome);
    Ok(())
}
