use std::path::Path;

use gitio::Git;
use land::check_hooks_path;
use verbs::args::{usage_report, UsageError};
use verbs::config::{config_path, config_refusal, read_config, write_config};
use verbs::context::{repository_error, repository_report};
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::{HooksPathError, SharedHooksPath};

use super::{decide_init, init_report, parse_init_args, InitDecision};
use crate::args::ParsedArgs;

const VERB: &str = "init";

pub fn run_init(args: &ParsedArgs, cwd: &Path) -> Report {
    let mut options = match parse_init_args(&args.rest) {
        Ok(options) => options,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report(VERB, &repository_error(cwd, error)),
    };
    let path = config_path(&common);
    let existing = match read_config(&System, &common) {
        Ok(existing) => existing,
        Err(error) => return config_refusal(VERB, &error, &path),
    };
    if let Some(old) = &existing {
        options.config.merge = old.merge.clone();
        options.config.join_wait_seconds = old.join_wait_seconds;
    }
    if options.config.receipts.is_none() {
        options.config.receipts = existing.as_ref().and_then(|old| old.receipts.clone());
    }
    if options.config.moot.is_none() {
        options.config.moot = existing.as_ref().and_then(|old| old.moot);
    }
    if options.config.checkpoint_remote.is_none() {
        options.config.checkpoint_remote = existing.as_ref().and_then(|old| old.checkpoint_remote.clone());
    }
    let decision = decide_init(existing.as_ref(), &options.config, options.replace);
    if matches!(decision, InitDecision::Write | InitDecision::Replace { .. }) {
        if let Err(error) = write_config(&System, &common, &options.config) {
            return failure_report(VERB, &error.reason);
        }
    }
    let shared = match check_hooks_path(&git) {
        Err(HooksPathError::Shared { value, scope, origin, folder }) => {
            Some(SharedHooksPath { value, scope, origin, folder })
        }
        _ => None,
    };
    init_report(&decision, &path, options.config.evidence.is_some(), shared.as_ref())
}
