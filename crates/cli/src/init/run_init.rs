//! `ccwuji init`: writes the repository's Wuji config.
//! No unit test: it runs git and reads and writes a real file; parse_init_args_tests, decide_init_tests,
//! init_report_tests and repository_report_tests cover its parts. The integration tests in tests/init_runs run the
//! ccwuji binary as a child process in a throwaway repository: the hotfix list, and the receipts list written,
//! kept by a repeat without --receipts, emptied by --receipts-none, refused when different and replaced with
//! --replace. tests/init_runs/init_shared_hooks.rs covers the shared core.hooksPath line and the shared_hooks object
//! through the binary, and shared_hooks null without one.

use std::path::Path;

use gitio::Git;
use land::{check_hooks_path, HooksPathError, SharedHooksPath};

use super::{decide_init, init_report, parse_init_args, InitDecision};
use crate::args::{usage_report, ParsedArgs, UsageError};
use crate::config::{config_path, read_config, write_config};
use crate::context::{repository_error, repository_report};
use crate::report::{failure_report, Report};
use crate::shell::config_refusal;

const VERB: &str = "init";

/// Reads the options from `args.rest`, finds the common dir from `cwd`, decides against the config already
/// there and writes on Write or Replace; the report says whether the config holds an evidence rule. Without
/// --receipts or --receipts-none the stored receipts list is kept, and without --moot or --moot-off the stored moot
/// key, with or without --replace. After that, land's check_hooks_path: a core.hooksPath it refuses as Shared goes to
/// the report, which warns of it; a relative value or a git failure reading it adds nothing, since the line only
/// warns and init still answers as it decided. A config that
/// cannot be read or decoded is a configuration error, exit 2, outcome "bad-config", nothing written.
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
    let existing = match read_config(&common) {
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
    let decision = decide_init(existing.as_ref(), &options.config, options.replace);
    if matches!(decision, InitDecision::Write | InitDecision::Replace { .. }) {
        if let Err(error) = write_config(&common, &options.config) {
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
