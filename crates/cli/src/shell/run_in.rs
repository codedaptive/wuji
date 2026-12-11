//! The body of run: one parsed command line taken to its report, with the version read, the rename's move and the
//! folder read given. Unit tests: shell/run_in_tests, with all three faked. The integration tests that cover the
//! whole line through the ccwuji binary: crates/cli/tests/log_restore_runs/run_git_floor_tests.rs,
//! crates/cli/tests/rename_runs (the rename's move), and the cases listed in shell/run.rs that are still to write.

use std::path::Path;

use gitio::Git;

use super::{
    dispatch, fill_repeat, floor_command, git_floor, left_old_lines, load_config, moves_store, ShellContext, ShellIo,
};
use crate::args::{parse_args, usage_report, ParsedArgs};
use crate::config::protected_refs;
use crate::context::{actor_for, context_report, repository_error, repository_report};
use crate::moot::{facts_from_context, RUN_FACTS};
use crate::report::Report;

/// The report of `argv` (without the program name) run in `cwd`, and whether to render it as JSON. The line is
/// parsed (a line parse_args cannot read, an evidence, folder or guard line naming no sub-verb included, is its usage
/// report, before the floor); then git_floor calls `io.read_version` once (for every verb but the exempt ones) and
/// stops with its report, its next step naming floor_command's command, before anything else runs. Then, for a verb
/// that reads the store (moves_store), `io.move_old_state` runs the rename's move once, before any folder or config
/// read (they read the new names); its refusal is the report and no verb runs, and the old files it left are named
/// in the lines after the verb's own, whatever the verb reports. Every verb then gets its actor (a read-only or setup
/// verb acts as nobody, ""); an agent verb reads its folder through `io.read_folder` as actor_for asks, first, and
/// no other kind reads one (a setup verb, install or uninstall, reads no folder or config); verbs that need the
/// config load it and the protected list. The verb runs with the context built, carrying `io.folders_wait`; just
/// before it runs, moot's RUN_FACTS is set from that context (facts_from_context) for the MOOT-aware mode, once per
/// process. A parsed line's report has its next's THE_REPEAT filled with `argv` (fill_repeat).
pub(crate) fn run_in(argv: &[String], cwd: &Path, io: &ShellIo) -> (Report, bool) {
    match parse_args(argv) {
        Err(error) => (usage_report(&error), error.json),
        Ok(args) => {
            let (json, verb) = (args.json, args.verb);
            let report = git_floor(verb.name, &floor_command(&args), io.read_version)
                .and_then(|()| {
                    if moves_store(verb.kind) {
                        (io.move_old_state)(verb.name, cwd)
                    } else {
                        Ok(Vec::new())
                    }
                })
                .map_or_else(
                    |refusal| refusal,
                    |left_old| {
                        let mut report = shell_context(args, cwd, io).map_or_else(
                            |refusal| refusal,
                            |context| {
                                // A second run in one process (the unit tests) keeps the first run's facts.
                                let _ = RUN_FACTS.set(facts_from_context(&context));
                                dispatch(&context, cwd)
                            },
                        );
                        report.lines.extend(left_old_lines(&left_old));
                        report
                    },
                );
            (fill_repeat(report, argv), json)
        }
    }
}

fn shell_context(args: ParsedArgs, cwd: &Path, io: &ShellIo) -> Result<ShellContext, Report> {
    let verb = args.verb.name;
    let mut folder = None;
    let slot = &mut folder;
    let actor = actor_for(args.verb, args.actor.as_deref(), move || {
        let read = (io.read_folder)(cwd).map_err(|error| context_report(verb, &error))?;
        Ok(&slot.insert(read).record)
    })?;
    let config = match (args.verb.needs_config, &folder) {
        (false, _) => None,
        (true, Some(folder)) => Some(load_config(verb, &folder.common)?),
        (true, None) => {
            let common =
                Git::new(cwd).common_dir().map_err(|error| repository_report(verb, &repository_error(cwd, error)))?;
            Some(load_config(verb, &common)?)
        }
    };
    let protected = config.as_ref().map(protected_refs).unwrap_or_default();
    Ok(ShellContext { args, actor, folder, config, protected, folders_wait: io.folders_wait })
}
