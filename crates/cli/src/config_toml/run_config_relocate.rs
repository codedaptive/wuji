use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::context::{repository_error, repository_report};
use verbs::report::Report;
use wuji_api::GitRepo;

use super::relocate_merge_toml;
use crate::shell::ShellContext;

const VERB: &str = "config-relocate";

pub fn run_config_relocate(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    if args.key.is_some() || args.dash_dash.is_some() || !args.rest.is_empty() {
        let reason = "config-relocate takes no --actor, --key or arguments".into();
        return usage_report(&UsageError { verb: Some(VERB.into()), reason, json: args.json });
    }
    match Git::new(cwd).common_dir() {
        Ok(common) => relocate_merge_toml(&common),
        Err(error) => repository_report(VERB, &repository_error(cwd, error)),
    }
}
