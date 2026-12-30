use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::config::{add_merge_pairs, config_path, config_refusal, read_config, toml_refusal_text, ConfigError};
use verbs::lock::{lock_report, locked_uninit_act};
use verbs::opkey::op_key;
use verbs::report::Report;
use wuji_api::{GitRepo, LogOps};
use wuji_system::System;
use wuji_types::LockName;

use super::{
    failed, no_config_report, parse_uninit_args, read_anything_left, read_uninit_facts, remove_uninit,
    remove_wuji_toml, uninit_findings, uninit_left_report, uninit_refusal_report, uninit_removed_report,
    uninit_steps_lines,
};
use crate::config_toml::read_merge_toml;
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "uninit";

pub fn run_uninit(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    if let Err(reason) = parse_uninit_args(&args.rest, args.dash_dash) {
        return usage_report(&UsageError { verb: Some(VERB.into()), reason, json: args.json });
    }
    match run(context, &Git::new(cwd)) {
        Ok(report) | Err(report) => report,
    }
}

fn run(context: &ShellContext, git: &Git) -> Result<Report, Report> {
    let common = git.common_dir().map_err(failed)?;
    let key = op_key(context.args.key.as_deref(), VERB, &common, &[]);
    let config = read_config(&System, &common).map_err(|error| config_refusal(VERB, &error, &config_path(&common)))?;
    let state = common.join("wuji");
    let wait = context.folders_wait;
    let Some(mut config) = config else {
        return uninit_without_config(context, git, &common, &key);
    };
    let (path, pairs) = read_merge_toml(&common);
    add_merge_pairs(&mut config, pairs).map_err(|reason| {
        config_refusal(VERB, &ConfigError { reason: toml_refusal_text(&path, &reason) }, &path)
    })?;
    let git = &git.clone().with_merge_rules(config.merge_rules());
    let zones: Vec<_> = config.zones.keys().cloned().collect();
    let removal = with_op_log(git, &common, |log| {
        note_recovered(locked_uninit_act(log, &zones, &key, wait, config.join_wait(), &wait_notice, VERB, || {
            let findings = uninit_findings(&read_uninit_facts(git, &config, &context.actor)?);
            if let Some((first, rest)) = findings.split_first() {
                return Err(uninit_refusal_report(first, rest));
            }
            let mut held = vec![LockName::Land];
            held.extend(zones.iter().cloned().map(LockName::Join));
            held.push(LockName::Folders);
            remove_uninit(git, &common, &context.actor, config.remote.as_deref(), wait, &held)
        }))
    })?;
    let left = finish_state(&state);
    if !left.is_empty() {
        return Err(uninit_left_report(uninit_steps_lines(&removal, ""), &left));
    }
    remove_wuji_toml(&common, Some(&removal))?;
    Ok(uninit_removed_report(&removal))
}

fn uninit_without_config(context: &ShellContext, git: &Git, common: &Path, key: &str) -> Result<Report, Report> {
    let state = common.join("wuji");
    let exists = state.try_exists().map_err(failed)?;
    let wait = context.folders_wait;
    let left = with_op_log(git, common, |log| {
        note_recovered(locked_uninit_act(log, &[], key, wait, context.join_wait(), &wait_notice, VERB, || {
            let left = read_anything_left(git)?;
            if !left || !exists {
                log.clear_dead_locks(&[LockName::Land, LockName::Folders])
                    .map_err(|error| lock_report(VERB, &error))?;
            }
            Ok(left)
        }))
    })?;
    if !left || !exists {
        let paths = finish_state(&state);
        if !paths.is_empty() {
            return Err(uninit_left_report(vec![], &paths));
        }
    }
    if !left {
        remove_wuji_toml(common, None)?;
    }
    Ok(no_config_report(left))
}

fn finish_state(state: &Path) -> Vec<PathBuf> {
    let locks = state.join("locks");
    let _ = fs::remove_dir(&locks);
    let _ = fs::remove_dir(state);
    let mut left = entries_or_folder(state);
    left.retain(|path| path != &locks);
    left.extend(entries_or_folder(&locks));
    left.sort();
    left
}

fn entries_or_folder(folder: &Path) -> Vec<PathBuf> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Vec::new(),
        Err(_) => return vec![folder.to_owned()],
    };
    let mut paths = Vec::new();
    let mut unreadable = false;
    for entry in entries {
        match entry {
            Ok(entry) => paths.push(entry.path()),
            Err(_) => unreadable = true,
        }
    }
    if paths.is_empty() || unreadable {
        paths.push(folder.to_owned());
    }
    paths
}
