//! run_folder_narrow: `ccwuji folder narrow <folder path>`, a request or zone folder's cone set back to what its record
//! asks (SPEC-cli 05).
//! No sibling test: it reads the record and runs folders' narrow through run_cone_verb, whose header names the tests
//! that cover it; zone_merge_paths_tests covers the zone folder's paths.

use std::path::Path;

use folders::make::read_zone_merge;
use folders::{narrow, FolderKind};
use oplog::KillPidProbe;

use super::{folder_error_report, run_cone_verb, unknown_zone_report, zone_merge_paths};
use crate::config::Config;
use crate::report::Report;
use crate::shell::ShellContext;

/// run_cone_verb with folders' narrow on the folder. A request folder's cone is its record's work-order and needed
/// paths, which narrow reads itself, so no paths are passed. A zone folder's are its zone's paths as folder refresh
/// sets them, with each partner zone's while its record names a merge (read_zone_merge), by zone_merge_paths; a zone
/// the config does not name is unknown_zone_report, and a failed read of the record or narrow's refusal
/// folder_error_report's.
pub fn run_folder_narrow(context: &ShellContext, config: &Config, cwd: &Path, path: &Path) -> Report {
    run_cone_verb(context, cwd, path, "narrow", &|git, folder| {
        let paths = match folder.record.kind {
            FolderKind::Zone => {
                let merge = read_zone_merge(&folder.git_dir).map_err(|error| folder_error_report("narrow", &error))?;
                let partners = merge.map(|merge| merge.partners).unwrap_or_default();
                let partners: Vec<String> = partners.into_iter().map(|partner| partner.zone).collect();
                zone_merge_paths(config, &folder.record.zone, &partners)
                    .map_err(|unknown| unknown_zone_report(&unknown, config))?
            }
            _ => Vec::new(),
        };
        narrow(git, &folder.toplevel, &paths, &KillPidProbe).map_err(|error| folder_error_report("narrow", &error))
    })
}
