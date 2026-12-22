//! The words of `ccwuji init` after its globals, read into the config it is to write.

use std::collections::BTreeMap;

use folders::{DEFAULT_BUILD_DIR, DEFAULT_FLOOR_BYTES};
use snapshot::DEFAULT_SIZE_CAP;

use super::{read_list_flag, read_moot_flag, read_once_flag, read_rule_flag, InitOptions, InitRead};
use land::{EvidenceRule, HotfixRule};

use crate::config::{Config, FormatterConfig};

/// Reads `rest` word by word; each word is offered to read_rule_flag, then read_moot_flag, then read_once_flag, then
/// read_list_flag, and
/// one that none of them reads is refused with "unknown init argument <word>". read_rule_flag reads the eight rule
/// flags: --require-land, --require-publish and --require-hotfix repeat, --require-none at most once and never with
/// them; with none of the four the config has no evidence rule, and --require-none sets all three lists empty.
/// --require-hotfix sets the hotfix list and needs --require-land or --require-publish: the list lives inside the
/// evidence rule (SPEC-land 11), and none of them leaves no hotfix list. --save-refuse repeats,
/// --save-refuse-none at most once and never with it; with neither, save_refuse is None (no list set), and
/// --save-refuse-none sets it empty. --receipts and --receipts-none pair the same way, except that with neither,
/// receipts is None meaning "not given": run_init then keeps the stored list. read_moot_flag reads --moot (moot
/// Some(true)) and --moot-off (Some(false)), each at most once and never together; with neither, moot is None
/// meaning "not given": run_init then keeps the stored key. read_once_flag reads the six
/// once-valued flags: --origin, --integration and
/// --remote are required; --cap-bytes (default DEFAULT_SIZE_CAP), --floor-bytes (default DEFAULT_FLOOR_BYTES) and
/// --formatter-timeout are whole numbers, and --formatter-timeout comes with --formatter and only with it.
/// read_list_flag reads --replace, at most once, and the repeating --zone, --root-file, --build-dir and --formatter,
/// each value in the order given; build_dirs is [DEFAULT_BUILD_DIR] when no --build-dir is given. Every value is the
/// next word and is non-empty.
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
    let mut name = |flag: &str| read.once.remove(flag).ok_or(format!("{flag} is required"));
    let (origin_branch, integration_branch, remote) = (name("--origin")?, name("--integration")?, name("--remote")?);
    let cap_bytes = number(&read.once, "--cap-bytes")?.unwrap_or(DEFAULT_SIZE_CAP);
    let floor_bytes = number(&read.once, "--floor-bytes")?.unwrap_or(DEFAULT_FLOOR_BYTES);
    let (evidence, hotfix, save_refuse, receipts) = rules(&mut read)?;
    let moot = moot(&read)?;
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
        evidence,
        hotfix,
        save_refuse,
        receipts,
        join_wait_seconds: None,
        merge: Default::default(),
        moot,
    };
    Ok(InitOptions { config, replace: read.replace })
}

/// What `rules` reads: the evidence rule, its hotfix list, the save_refuse list and the receipts list.
type Rules = (Option<EvidenceRule>, Option<HotfixRule>, Option<Vec<String>>, Option<Vec<String>>);

/// The evidence rule, its hotfix list, the save_refuse list and the receipts list from the rule flags read.
fn rules(read: &mut InitRead) -> Result<Rules, String> {
    let mut list = |flag: &str| read.lists.remove(flag).unwrap_or_default();
    let (land, publish, names) = (list("--require-land"), list("--require-publish"), list("--require-hotfix"));
    let none = read.nones.contains("--require-none");
    let evidence = match (none, land.is_empty() && publish.is_empty(), names.is_empty()) {
        (true, false, _) => {
            return Err("--require-none is refused with --require-land or --require-publish".to_string())
        }
        (true, true, false) => return Err("--require-none is refused with --require-hotfix".to_string()),
        (false, true, false) => return Err("--require-hotfix needs --require-land or --require-publish".to_string()),
        (false, true, true) => None,
        _ => Some(EvidenceRule { land, publish }),
    };
    let hotfix = (none || !names.is_empty()).then_some(HotfixRule { names });
    Ok((evidence, hotfix, patterns(read, "--save-refuse")?, patterns(read, "--receipts")?))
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
