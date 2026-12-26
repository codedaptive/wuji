//! run_status: `ccwuji status [--json]`, the agent verb that says where a request or attempt folder stands and
//! its next step, and in a zone folder whether a zone replay is paused there.
//! No unit test: it runs git through read_status and reads the pause file; status_report_tests,
//! zone_status_report_tests and the other status unit tests cover what it reports. The integration tests
//! crates/cli/tests/status_need_runs/{status,status_attempt_folder_tests}.rs cover, with the ccwuji binary as a child
//! process in a request folder made by the landing verbs in a throwaway repository (tests running real git set
//! GIT_CONFIG_GLOBAL=/dev/null and GIT_CONFIG_NOSYSTEM=1):
//! - status.rs: paths under a left-out folder are listed in `left_out` and the saved line reads "everything else is
//!   saved";
//! - in an attempt folder: exit 0, attempt k's own branch and snapshot, next ccwuji save or the wait for
//!   the harness, never join (status_attempt_folder_tests.rs);
//! - a zone folder with no paused replay: exit 0, `paused` null, next "nothing to resolve here";
//! - any argument is exit 2;
//! - --json gives one object;
//! - status moves no ref and leaves the repository's files alone (refs, index and op log unchanged); its answer
//!   carries savings, so the binary's edge (entry/main_entry, through record_savings),
//!   appends one line carrying it to the user's savings.jsonl, outside the repository.
//!
//! crates/cli/tests/status_need_runs/status_partners_tests.rs covers a request folder's base, partners and
//! partner_moved members, after gaps and before savings, for a request cut with and without `--with`.
//!
//! crates/cli/tests/across_kits/zone_pause/after_publish_pause.rs (status_reports_zone_pause) covers a zone folder
//! after-publish paused: exit 0, `paused` {commit, onto, files}, next `ccwuji resolve --actor <name>`.
//!
//! crates/cli/tests/status_need_runs/savings.rs covers the "[ccwuji] tokens saved" line first in the plain answer, the
//! --json "savings" object with its baseline equal to git status plus git diff HEAD over the folder, the switch that
//! drops the line, and the savings.jsonl line written whatever the switch says.

use gitio::Git;
use verbs::config::snapshot_settings_for;
use verbs::context::FolderContext;
use verbs::report::{failure_report, Report};
use verbs::zone_pause::read_zone_pause;
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::{FolderKind, ListedRecord};

use super::{
    attempt_status_report, checkout_status_report, progress_branch, read_base_status, read_checkout_status,
    read_status, status_queries, status_report, with_base_status, zone_status_report, StatusState,
};
use crate::args::no_arguments_report;
use crate::record_for_verb;
use crate::savings::with_counted_savings;
use crate::shell::ShellContext;

pub fn run_status(context: &ShellContext) -> Report {
    let args = &context.args;
    if let Some(usage) = no_arguments_report("status", &args.rest, args.json) {
        return usage;
    }
    let (Some(folder), Some(config)) = (&context.folder, &context.config) else {
        let what = "status runs with its folder and the Wuji config, and the shell gave it neither";
        return failure_report("status", what);
    };
    let git = Git::new(&folder.toplevel);
    if let ListedRecord::Checkout(record) = &folder.record {
        return read_checkout_status(&git, record, &folder.toplevel)
            .map_or_else(|refusal| refusal, |status| checkout_status_report(&status));
    }
    let record = match record_for_verb("status", folder) {
        Ok(record) => record,
        Err(refusal) => return refusal,
    };
    let report = match record.kind {
        FolderKind::Zone => zone_status(folder, &record.zone),
        _ => match read_status(folder, &snapshot_settings_for(config), &context.actor, "status") {
            Err(refusal) => return refusal,
            Ok(state) => report_for(&git, folder, record.kind, &state),
        },
    };
    with_counted_savings(report, &status_queries(), &|query| git.output_chars(&folder.toplevel, query))
}

fn zone_status(folder: &FolderContext, zone: &str) -> Report {
    read_zone_pause(&System, &folder.git_dir, &folder.toplevel).map_or_else(
        |why| failure_report("status", &why),
        |paused| zone_status_report(zone, paused.as_ref()),
    )
}

fn report_for(git: &Git, folder: &FolderContext, kind: FolderKind, state: &StatusState) -> Report {
    match kind {
        FolderKind::Attempt(k) => progress_branch(&state.zone, &state.request, kind).map_or_else(
            |error| failure_report("status", &error.reason),
            |branch| attempt_status_report(k, &branch, state),
        ),
        FolderKind::Request => read_base_status(git, folder, "status").map_or_else(
            |refusal| refusal,
            |status| with_base_status(status_report(state), &status),
        ),
        FolderKind::Zone => status_report(state),
    }
}
