//! run_need: `ccwuji need <path>... [--key <key>] [--json]`, the agent verb that adds paths to its folder's cone.
//! No unit test: it takes the lock, runs git, the op log and folders::need_waiting; need_report_tests,
//! refused_paths_report_tests, need_error_report_tests and need_with_next_tests cover what it reports. The integration
//! test crates/cli/tests/status_need_runs/run_need_tests.rs covers, with the ccwuji binary in a throwaway repository:
//! no path is usage without work; a missing zone branch refuses before writing
//! (need_with_a_missing_zone_branch_refuses_before_writing); an unreadable record of another folder does not change a
//! completed need (need_does_not_read_other_folders_for_its_next_step). The integration tests
//! crates/cli/tests/status_need_runs/need.rs cover, with the ccwuji binary as a child process in a request folder
//! made by the landing verbs in a throwaway repository (tests running real git set GIT_CONFIG_GLOBAL=/dev/null and
//! GIT_CONFIG_NOSYSTEM=1):
//! - need adds a path to the folder's cone and its record, exit 0, the record naming the folder's actor;
//! - need of several paths adds the new ones in one call (need_multi_path.rs), one line and item per path;
//! - a repeat answers already-done;
//! - a path outside the work order says it is recorded as a gap;
//! - a held join lock is exit 4;
//! - next is the one status gives;
//! - an attempt folder is refused.

use folders::{gaps, need_waiting};
use gitio::Git;
use oplog::KillPidProbe;

use super::{need_error_report, need_report, need_with_next, read_need_paths};
use crate::args::{usage_report, UsageError};
use crate::config::snapshot_settings_for;
use crate::context::FolderContext;
use crate::join::attempt_refusal;
use crate::lock::{lock_name_for, locked_act_waiting};
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::status::{read_branch_tips, read_progress};

/// One or more paths, else usage_report. An attempt folder is refused by attempt_refusal: keep carries only the
/// attempt's commits, not its needed paths. A missing folder or config is a failure here. Before any lock, so a
/// refusal changes nothing: the paths are checked (read_need_paths, `.` among its refusals), and so is what the next
/// step reads that need's write cannot change: the record names a request, and the request and zone branches exist
/// (read_branch_tips, missing_branch_report's refusal). Then, under `join-<zone>` from the verb table with recover
/// first (locked_act_waiting), one folders::need_waiting call adds the whole list (SPEC-cli 02: recover, then one
/// need_waiting, so one record write and one sparse-checkout write); need_waiting takes the folders lock itself,
/// waiting up to `context.folders_wait` for a holder while join-<zone> stays held, then busy (exit 4,
/// need_error_report naming the holder), so the cli does not hold it too. The key (--key, else the verb and the
/// folder with no moves) names the lock's holder. Whether each path was added comes from need_waiting's
/// Needed.added, already-done when none was; the gaps from the record it returns. next is status_next of
/// read_progress for the folder as need left it, which reads no paths and no other folder's record; once need has
/// written, a failed read keeps need's report and gives next "ccwuji status" (need_with_next).
pub fn run_need(context: &ShellContext) -> Report {
    act(context).unwrap_or_else(|report| report)
}

fn act(context: &ShellContext) -> Result<Report, Report> {
    let args = &context.args;
    if args.rest.is_empty() {
        let reason = "need takes one or more paths".to_string();
        return Err(usage_report(&UsageError { verb: Some("need".to_string()), reason, json: args.json }));
    }
    if let Some(refusal) = context.folder.as_ref().and_then(|folder| attempt_refusal("need", &folder.record)) {
        return Err(refusal);
    }
    let (Some(folder), Some(config)) = (&context.folder, &context.config) else {
        let what = "need runs with its folder and the Wuji config, and the shell gave it neither";
        return Err(failure_report("need", what));
    };
    let git = Git::new(&folder.toplevel);
    let clean = read_need_paths(&git, &folder.toplevel, &args.rest)?;
    let Some(request) = folder.record.request.as_deref() else {
        return Err(failure_report("need", "this folder's record names no request"));
    };
    read_branch_tips(&git, &folder.record.zone, request, "need")?;
    let Some(lock) = lock_name_for(args.verb.lock, &folder.record.zone) else {
        return Err(failure_report("need", "the verb table gives need no lock; need runs under join-<zone>"));
    };
    let needed = locked_act_waiting(
        &git,
        &folder.common,
        &lock,
        &op_key(args.key.as_deref(), "need", &folder.toplevel, &[]),
        context.join_wait(), &KillPidProbe,
        "need",
        || {
            need_waiting(&git, &folder.toplevel, &clean, &context.actor, &KillPidProbe, context.folders_wait)
                .map_err(|error| need_error_report(&error))
        },
    )?;
    let report = need_report(&clean, &needed.added, &gaps(&needed.record), String::new());
    let progress = read_progress(
        &FolderContext { record: needed.record, ..folder.clone() },
        &snapshot_settings_for(config),
        &context.actor,
        "need",
    );
    Ok(need_with_next(report, progress.map(|(state, _)| state)))
}
