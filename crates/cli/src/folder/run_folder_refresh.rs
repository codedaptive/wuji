//! run_folder_refresh: `ccwuji folder refresh <zone folder path> [--with <zone>]...`, a zone folder's sparse paths set
//! to its zone's paths and the root files in the config, then the folder brought to its zone branch's tip
//! (refresh_plain), or with partners put on a merge of its zone's tip with theirs (refresh_onto_merge).
//! No sibling test: it takes a real lock and runs git, the op log and folders; refresh_report_tests,
//! refresh_folder_refusal_tests, unknown_zone_report_tests, zone_folder_paths_tests and zone_merge_paths_tests cover
//! its decisions. The integration test crates/cli/tests/folder_runs/run_folder_refresh_tests.rs covers it through the
//! binary: a zone folder given relative to the cwd widened to the config's new paths and brought to the tip, then a
//! repeat already-refreshed with nothing changed; a request folder and an attempt folder refused, next ccwuji join,
//! nothing changed; an unstaged edit in the way and a staged change matching no zone commit each refuse the move, the
//! work kept, the unstaged edit's next ending with the repeat; a plain directory and a plain git worktree each exit 3
//! not-a-folder; a zone folder whose zone the config no longer names exit 3 refused, next ccwuji init --replace with
//! the zone; the join-<zone> lock held by a live pid exit 4 busy; each with the folder unchanged.
//! run_folder_refresh_with_tests.rs covers --with: the folder on the merge and the plain refresh back, a merge
//! recorded with the folder never moved onto it finished by the plain refresh, and a request partner exit 2.
//! partner_receipts_tests.rs covers --with settling a receipt path to the side merged so far, the settled field and
//! line, in JSON and text.

use std::path::Path;

use folders::read_zone_merge;
use gitio::Git;
use join::PartnerName;
use oplog::{read_op_log, KillPidProbe, LockName};

use super::{
    read_folder_at, refresh_folder_refusal, refresh_onto_merge, refresh_plain, unknown_zone_report, zone_folder_paths,
    zone_merge_paths, RefreshFacts,
};
use crate::args::{check_partner_names, usage_report, UsageError};
use crate::config::Config;
use crate::context::{repository_error, repository_report};
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, ExitCode, Report};
use crate::shell::ShellContext;

const VERB: &str = "folder";

/// `path` is taken from `cwd` when relative and read as the top of its worktree, the path the report and its repeat
/// name. Before any lock: its folder record by read_folder_at (none, or git finding no worktree there, is exit 3
/// "not-a-folder"); a request or attempt folder is refresh_folder_refusal's; a zone the config does not name is
/// unknown_zone_report; `partners` (zones, in the order given) are refused as `folder request --with` refuses them
/// (check_partner_names: the folder's own zone, or a zone named twice, is folder's usage, exit 2), then a partner the
/// config does not name is unknown_zone_report.
/// Under join-<zone> after recover (locked_act), keyed by --key or op_key("folder-refresh", the folder): the op log,
/// refs/heads/zone/<zone>'s tip and the record's merge (read_zone_merge) read once, a failure saying nothing changed;
/// then refresh_plain with no partners, else refresh_onto_merge with the config (its receipts settle the merge; its
/// report carries the settled paths onto "zone", except a bring-back from another merge that is not Done).
pub fn run_folder_refresh(
    context: &ShellContext,
    config: &Config,
    cwd: &Path,
    path: &Path,
    partners: &[String],
) -> Report {
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report(VERB, &repository_error(cwd, error)),
    };
    let (folder, record) = match read_folder_at(&cwd.join(path), "refresh", not_a_folder) {
        Ok(read) => read,
        Err(report) => return report,
    };
    if let Some(report) = refresh_folder_refusal(&folder, &record) {
        return report;
    }
    let zone = record.zone.as_str();
    let Some(paths) = zone_folder_paths(config, zone) else {
        return unknown_zone_report(zone, config);
    };
    let names: Vec<PartnerName> =
        partners.iter().map(|name| PartnerName { zone: name.clone(), request: None }).collect();
    if let Err(reason) = check_partner_names(zone, &names) {
        return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: context.args.json });
    }
    let merge_paths = match zone_merge_paths(config, zone, partners) {
        Ok(merge_paths) => merge_paths,
        Err(unknown) => return unknown_zone_report(&unknown, config),
    };
    let key = op_key(context.args.key.as_deref(), "folder-refresh", &folder, &[]);
    locked_act(&git, &common, &LockName::Join(zone.to_string()), &key, &KillPidProbe, VERB, || {
        let unchanged = format!("the zone folder {} is unchanged", folder.display());
        let unread = |what: String| failure_report(VERB, &format!("{what}; {unchanged}"));
        let records = read_op_log(&common).map_err(|_| unread("the op log could not be read".to_string()))?.records;
        let zone_ref = format!("refs/heads/zone/{zone}");
        let tip = match git.read_ref(&zone_ref) {
            Ok(Some(tip)) => tip,
            Ok(None) => return Err(unread(format!("{zone_ref} does not exist"))),
            Err(_) => return Err(unread(format!("git could not read {zone_ref}"))),
        };
        let git_dir = git.git_dir(&folder).map_err(|error| unread(format!("git could not name its git dir: {error}")))?;
        let merge = read_zone_merge(&git_dir).map_err(|error| unread(format!("its record: {error}")))?;
        let folders_wait = context.folders_wait;
        let facts = RefreshFacts { git: &git, folder: &folder, record: &record, records, tip, merge, folders_wait };
        match partners.is_empty() {
            true => refresh_plain(&facts, &paths, partners),
            false => refresh_onto_merge(&facts, config, &paths, &merge_paths, partners),
        }
    })
    .unwrap_or_else(|report| report)
}

/// Exit 3 "not-a-folder": nothing at `path` is a folder Wuji made, for `reason`; nothing changed. ccwuji folder zone
/// makes a zone folder.
fn not_a_folder(path: &Path, reason: &str) -> Report {
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "not-a-folder".to_string(),
        lines: vec![format!("{} is not a Wuji folder: {reason}", path.display()), "nothing changed".to_string()],
        owner: None,
        next: format!("ccwuji folder zone <zone> {} --actor <name> makes a zone folder there", path.display()),
        fields: Vec::new(),
    }
}
