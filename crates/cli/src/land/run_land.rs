//! run_land: `ccwuji land <commit> [--resolution <commit>]`, a reviewed squash landed on integration under the land
//! lock as a member of the landing batch (land_checked: land's land_batch_checked_settling, or with a resolution
//! land_batch_checked_with_resolution, under the config's evidence rule, its receipt paths settled to integration's
//! side), and the integration folder moved with integration. --key names the lock holder only, never passed to the
//! op log; repeat safety comes from land's answers (a repeat of a landed squash answers Landed) and from the
//! stopped-move finish: before land's call, finish_stopped_move moves an integration folder a stopped run left on
//! the old commit onto integration's tip. The folder's HEAD is never the measure of where it stands: it is the
//! branch's tip once land moves the ref. A refused move after the landing is not finished by a repeat, since another
//! zone may append to the batch meanwhile.
//! No sibling test: it takes a real lock and runs git, the op log and land; parse_land_args_tests,
//! land_report_tests, resolution_refusal_report_tests, with_resolution_tests, note_finished_move_tests and landing's
//! land_error_report_tests, evidence_refusal_report_tests and with_no_evidence_required_tests cover its decisions.
//! The integration tests in crates/cli/tests/land_runs/land_flow/ cover it through the binary: landing.rs land by
//! fast-forward and by merge commit, with and without an integration folder, conflicted (exit 1 with the files and
//! integration unmoved), another zone's squash landing in the batch, a repeat after Landed answering landed with no
//! further op, a change ID word (exit 2), the land lock held by a live pid (exit 4) and without a config (exit 2,
//! next ccwuji init); batch.rs two zones landing as one batch in order, a repeat of the first member reporting the
//! batch's tip, a second squash of a zone already in the batch refused (zone-in-batch), and a batch of one keeping
//! the single-landing text; killed.rs the stopped-move finish (a kill after land's op and before the folder move,
//! then a plain repeat moves the folder and the report's first line says so); stopped.rs a staged edit in the
//! integration folder left untouched while the peer's squash lands, a repeat refusing a staged edit to a moved path
//! or an unmerged folder index, and a refused move after the landing cleared, backed out and landed again.
//! crates/cli/tests/land_runs/land_flow/evidence_land.rs covers the evidence answers: evidence-missing with integration
//! unmoved, landed once `approval` is recorded, and no-evidence-rule; land_flow/no_evidence_required.rs the "no
//! evidence required" line; land_flow/resolution.rs the landing on a resolution: landed and repeated with no further
//! op, not-conflicted for a fast-forward and a clean merge, outside-conflicts, evidence-missing, zone-in-batch and
//! busy as the plain landing's, and `--resolution` with no commit or given twice (exit 2); land_flow/no_integration.rs
//! a missing integration branch refused (exit 3) with nothing moved.
//! Integration tests to write (not written here): the acceptance checks of land.

use std::path::Path;

use gitio::Git;
use oplog::{KillPidProbe, LockName};

use super::{land_checked, parse_land_args};
use crate::args::{usage_report, UsageError};
use crate::config::Config;
use crate::guard::guard_refs_for;
use crate::integration_folder::{finish_stopped_move, note_finished_move};
use crate::landing::with_no_evidence_required;
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

pub(super) const VERB: &str = "land";

/// Every answer once the config is loaded ends with the "no evidence required" line when its rule has both lists
/// empty (with_no_evidence_required). The commit and the resolution read by parse_land_args (an Err is land's usage
/// report, exit 2, before git runs); then, under the land lock after recover (locked_act), keyed by --key or
/// op_key("land", the common dir), a stopped integration folder move finished (finish_stopped_move) and land_checked
/// run. A finished stopped move is the first line of every report after it, refusals included (note_finished_move).
/// The repeat named in a stopped run's next carries `--resolution <resolution>` when one was given.
pub fn run_land(context: &ShellContext, cwd: &Path) -> Report {
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before land runs");
    };
    with_no_evidence_required(locked_land(context, config, cwd), config.evidence.as_ref())
}

fn locked_land(context: &ShellContext, config: &Config, cwd: &Path) -> Report {
    let args = &context.args;
    let words = match parse_land_args(&args.rest) {
        Ok(words) => words,
        Err(reason) => return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json }),
    };
    let git = Git::new(cwd).with_merge_rules(config.merge_rules());
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let refs = guard_refs_for(config);
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let repeat = match &words.resolution {
        Some(resolution) => format!("ccwuji land {} --resolution {resolution} --actor <name>", words.commit),
        None => format!("ccwuji land {} --actor <name>", words.commit),
    };
    locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
        let integration = &refs.integration_branch;
        let finished =
            finish_stopped_move(&git, config, &common, VERB, integration, &context.actor, &repeat, context.folders_wait)?;
        land_checked(&git, &common, &refs, &words, &context.actor, &repeat, config, context.folders_wait)
            .map(|report| note_finished_move(report, finished.as_ref()))
            .map_err(|report| note_finished_move(report, finished.as_ref()))
    })
    .unwrap_or_else(|report| report)
}
