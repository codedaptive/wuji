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
use wuji_types::FolderKind;

use super::{
    attempt_status_report, progress_branch, read_base_status, read_status, status_queries, status_report,
    with_base_status, zone_status_report, StatusState,
};
use crate::args::no_arguments_report;
use crate::savings::with_counted_savings;
use crate::shell::ShellContext;

/// Any argument is no_arguments_report's usage report. The shell gives an agent verb its folder and a verb that
/// needs the config its config; a missing one is a failure here. A zone folder (actor_for lets status run there)
/// is zone_status: read_status needs a request, which a zone folder has none of. Otherwise read_status with
/// the config's snapshot settings, reported by status_report, which in a request folder gains what the folder stands
/// on (report_for); in attempt folder k it reports attempt k's own branch
/// and snapshot by attempt_status_report, whose next is ccwuji save or the wait for the harness, never join. A Done
/// report gets its savings by with_counted_savings, after its own fields: two more git reads of the whole folder
/// (status_queries: git status and git diff HEAD), their output characters summed by Git::output_chars, whose
/// read-only runs set GIT_OPTIONAL_LOCKS=0 and keep diff.autoRefreshIndex off, so the count leaves the folder's index
/// as it was. A count that fails drops the savings, so the answer goes out without the line; any other report runs
/// no count.
/// No lock: status reads the repository only.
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
    let report = match folder.record.kind {
        FolderKind::Zone => zone_status(folder),
        _ => match read_status(folder, &snapshot_settings_for(config), &context.actor, "status") {
            Err(refusal) => return refusal,
            Ok(state) => report_for(&git, folder, &state),
        },
    };
    with_counted_savings(report, &status_queries(), &|query| git.output_chars(&folder.toplevel, query))
}

/// zone_status_report over the pause read from the zone folder's own git dir (read_zone_pause); a pause file that
/// cannot be read is failure_report naming it and why.
fn zone_status(folder: &FolderContext) -> Report {
    read_zone_pause(&System, &folder.git_dir, &folder.toplevel).map_or_else(
        |why| failure_report("status", &why),
        |paused| zone_status_report(&folder.record.zone, paused.as_ref()),
    )
}

/// attempt_status_report on attempt k's branch (progress_branch) for an attempt folder. For a request folder,
/// status_report with what it stands on (read_base_status, then with_base_status), whose base, partners and
/// partner_moved members follow the report's own fields, so they sit before the savings; a read that fails is
/// failure_report. A zone folder never reaches it (run_status sends it to zone_status); its arm is status_report.
fn report_for(git: &Git, folder: &FolderContext, state: &StatusState) -> Report {
    match folder.record.kind {
        FolderKind::Attempt(k) => progress_branch(&state.zone, &state.request, folder.record.kind).map_or_else(
            |error| failure_report("status", &error.reason),
            |branch| attempt_status_report(k, &branch, state),
        ),
        FolderKind::Request => read_base_status(git, folder).map_or_else(
            |error| failure_report("status", &error),
            |status| with_base_status(status_report(state), &status),
        ),
        FolderKind::Zone => status_report(state),
    }
}
