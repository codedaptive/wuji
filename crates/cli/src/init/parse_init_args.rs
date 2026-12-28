use std::collections::BTreeMap;

use wuji_types::{DEFAULT_BUILD_DIR, DEFAULT_FLOOR_BYTES, DEFAULT_SIZE_CAP};

use super::{read_list_flag, read_moot_flag, read_once_flag, read_rule_flag, InitOptions, InitRead};

use verbs::args::dash_led;
use verbs::config::{Config, FormatterConfig};

pub fn parse_init_args(rest: &[String]) -> Result<InitOptions, String> {
    let mut read = InitRead::default();
    let mut words = rest.iter();
    while let Some(flag) = words.next() {
        if read_rule_flag(flag, &mut words, &mut read.lists, &mut read.nones)?
            || read_moot_flag(flag, &mut read.moot)?
            || read_once_flag(flag, &mut words, &mut read.once)?
            || read_list_flag(flag, &mut words, &mut read)?
        {
            continue;
        }
        return Err(format!("unknown init argument {flag:?}"));
    }
    finish(read)
}

fn finish(mut read: InitRead) -> Result<InitOptions, String> {
    let [origin_branch, integration_branch, remote] =
        ["--origin", "--integration", "--remote"].map(|flag| read.once.remove(flag));
    let cap_bytes = number(&read.once, "--cap-bytes")?.unwrap_or(DEFAULT_SIZE_CAP);
    let floor_bytes = number(&read.once, "--floor-bytes")?.unwrap_or(DEFAULT_FLOOR_BYTES);
    let save_refuse = patterns(&mut read, "--save-refuse")?;
    let receipts = patterns(&mut read, "--receipts")?;
    let moot = moot(&read)?;
    let checkpoint_remote = checkpoint_remote(&mut read)?;
    let formatter = match (read.formatter.is_empty(), number(&read.once, "--formatter-timeout")?) {
        (true, None) => None,
        (true, Some(_)) => return Err("--formatter-timeout needs --formatter".to_string()),
        (false, None) => return Err("--formatter needs --formatter-timeout <seconds>".to_string()),
        (false, Some(timeout_seconds)) => Some(FormatterConfig { command: read.formatter, timeout_seconds }),
    };
    if read.build_dirs.is_empty() {
        read.build_dirs.push(DEFAULT_BUILD_DIR.to_string());
    }
    let config = Config {
        origin_branch,
        integration_branch,
        remote,
        zones: read.zones,
        root_files: read.root_files,
        build_dirs: read.build_dirs,
        cap_bytes,
        floor_bytes,
        formatter,
        evidence: None,
        save_refuse,
        receipts,
        join_wait_seconds: None,
        checkpoint_remote,
        merge: Default::default(),
        moot,
    };
    Ok(InitOptions { config, replace: read.replace })
}

fn checkpoint_remote(read: &mut InitRead) -> Result<Option<String>, String> {
    match read.once.remove("--checkpoint-remote") {
        Some(value) if dash_led(&value) => Err(format!("--checkpoint-remote needs a remote name, not {value:?}")),
        value => Ok(value),
    }
}

/// The moot key: Some(true) for --moot, Some(false) for --moot-off, None for neither, refused for both.
fn moot(read: &InitRead) -> Result<Option<bool>, String> {
    match (read.moot.contains("--moot"), read.moot.contains("--moot-off")) {
        (true, true) => Err("--moot-off is refused with --moot".to_string()),
        (on, off) => Ok((on || off).then_some(on)),
    }
}

/// The patterns of `flag` in order; None when neither it nor `<flag>-none` was given, empty for `<flag>-none` alone,
/// refused when both were.
fn patterns(read: &mut InitRead, flag: &str) -> Result<Option<Vec<String>>, String> {
    let patterns = read.lists.remove(flag).unwrap_or_default();
    match (read.nones.contains(&format!("{flag}-none")), patterns.is_empty()) {
        (true, false) => Err(format!("{flag}-none is refused with {flag}")),
        (false, true) => Ok(None),
        _ => Ok(Some(patterns)),
    }
}

/// The flag's value as a whole number of digits only (no sign), None when the flag was not given.
fn number(once: &BTreeMap<String, String>, flag: &str) -> Result<Option<u64>, String> {
    let Some(value) = once.get(flag) else {
        return Ok(None);
    };
    match value.bytes().all(|b| b.is_ascii_digit()).then(|| value.parse::<u64>()) {
        Some(Ok(number)) => Ok(Some(number)),
        _ => Err(format!("{flag} needs a whole number, not {value:?}")),
    }
}
