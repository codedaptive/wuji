//! hand_to_moot: hands one answer's events to MOOT, after the answer is written (SPEC-cli 01, "The MOOT-aware mode").
//! No unit test: it reads the process's environment, statics, clock, files and PATH and starts a process;
//! moot_kinds_tests, moot_on_tests, moot_record_tests and moot_args_tests cover its decisions, common_dir_from_tests
//! how the common dir is read, and the integration target crates/cli/tests/moot_runs covers it through the ccwuji
//! binary with a fake mootx01 on PATH.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use verbs::config::read_config;
use verbs::report::Report;
use wuji_system::System;

use super::{
    closed_ops, find_common_dir, find_mootx01, moot_args, moot_kinds, moot_on, moot_paths, moot_record, start_mootx01,
    RecordParts, NOTED_PATHS, RECOVERED, RUN_FACTS,
};
use crate::savings_record::{rfc3339_utc, savings_session};

/// In order, returning at the first step that fails or says no, with no process started, no file written and nothing
/// printed (the config is read to learn the switch unless CCWUJI_MOOT is 1 or 0): the kinds `report` carries
/// (moot_kinds over RECOVERED); none, and nothing else runs. The switch: moot_on over CCWUJI_MOOT and the config's
/// moot, from RUN_FACTS or, only when CCWUJI_MOOT is neither "1" nor "0" and the facts hold none, read from the
/// common dir's config (RUN_FACTS' repo, else find_common_dir from `cwd`, which starts no process); any error reads
/// as off. Then mootx01 on PATH (find_mootx01). The record's repo is filled by find_common_dir when RUN_FACTS has
/// none (not found leaves it null); paths from NOTED_PATHS or the report, ops from RECOVERED, session from
/// CODETEAM_SESSION, time now in UTC (a clock before the epoch drops the record). Then moot_record, moot_args and
/// start_mootx01.
pub fn hand_to_moot(report: &Report, cwd: Option<&Path>) {
    let recovered = RECOVERED.lock().map(|records| records.clone()).unwrap_or_default();
    let kinds = moot_kinds(report, &recovered);
    if kinds.is_empty() {
        return;
    }
    let env = std::env::var_os("CCWUJI_MOOT");
    let env_decides = matches!(env.as_ref().and_then(|env| env.to_str()), Some("1" | "0"));
    let mut facts = RUN_FACTS.get().cloned().unwrap_or_default();
    let config_moot = match facts.config_moot {
        None if !env_decides => {
            facts.repo = facts.repo.or_else(|| cwd.and_then(find_common_dir));
            facts
                .repo
                .as_deref()
                .and_then(|common| read_config(&System, common).ok().flatten())
                .and_then(|config| config.moot)
        }
        config_moot => config_moot,
    };
    if !moot_on(config_moot, env.as_deref()) {
        return;
    }
    let Some(program) = find_mootx01() else {
        return;
    };
    if facts.repo.is_none() {
        facts.repo = cwd.and_then(find_common_dir);
    }
    let noted = NOTED_PATHS.lock().map(|paths| paths.clone()).unwrap_or_default();
    let (paths, paths_more) = moot_paths(report, &noted);
    let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return;
    };
    let parts = RecordParts {
        version: env!("CARGO_PKG_VERSION").to_string(),
        time: rfc3339_utc(now.as_secs()),
        kinds,
        facts,
        paths,
        paths_more,
        ops: closed_ops(&recovered),
        session: savings_session(std::env::var_os("CODETEAM_SESSION").as_deref()),
    };
    let record = moot_record(&parts, report);
    start_mootx01(&program, &moot_args(&record, &parts.kinds));
}
