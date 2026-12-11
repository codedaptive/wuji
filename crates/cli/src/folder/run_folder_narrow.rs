//! run_folder_narrow: `ccwuji folder narrow <folder path>`, a request or zone folder's cone set back to what its record
//! asks (SPEC-cli 05).
//! No sibling test: it reads the record and runs folders' narrow_waiting through run_cone_verb, whose header names
//! the tests that cover it; zone_merge_paths_tests covers the zone folder's paths, cone_verb_error_tests and
//! cone_not_a_folder_tests its not-a-folder answers.

use std::path::Path;

use folders::make::read_zone_merge;
use folders::{narrow_waiting, FolderKind};
use oplog::KillPidProbe;

use super::{cone_verb_error, folder_error_report, run_cone_verb, unknown_zone_report, zone_merge_paths};
use crate::config::Config;
use crate::report::Report;
use crate::shell::ShellContext;

/// run_cone_verb with folders' narrow_waiting on the folder, waiting up to `context.folders_wait` for a held `folders`
/// lock (then busy, exit 4). A request folder's cone is its record's work-order and needed paths, which narrow reads
/// itself, so no paths are passed. A zone folder's are its zone's paths as folder refresh sets them, with each
/// partner zone's while its record names a merge (read_zone_merge), by zone_merge_paths; a zone the config does not
/// name is unknown_zone_report, and a failed read of the zone's merge record folder_error_report's. narrow's refusal is
/// cone_verb_error's for the kind of the record read: a record gone under the lock is cone_not_a_folder's for that
/// kind (SPEC-cli 01), any other refusal folder_error_report's.
pub fn run_folder_narrow(context: &ShellContext, config: &Config, cwd: &Path, path: &Path) -> Report {
    run_cone_verb(
        context,
        cwd,
        path,
        "narrow",
        &|git, folder| {
            let paths = match folder.record.kind {
                FolderKind::Zone => {
                    let merge =
                        read_zone_merge(&folder.git_dir).map_err(|error| folder_error_report("narrow", &error))?;
                    let partners = merge.map(|merge| merge.partners).unwrap_or_default();
                    let partners: Vec<String> = partners.into_iter().map(|partner| partner.zone).collect();
                    zone_merge_paths(config, &folder.record.zone, &partners)
                        .map_err(|unknown| unknown_zone_report(&unknown, config))?
                }
                _ => Vec::new(),
            };
            narrow_waiting(git, &folder.toplevel, &paths, &KillPidProbe, context.folders_wait)
                .map_err(|error| cone_verb_error("narrow", &error, &folder.record.kind))
        },
    )
}
