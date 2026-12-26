use wuji_system::System;
use std::path::Path;

use folders::make::read_zone_merge;
use folders::narrow_waiting;
use wuji_types::{FolderKind, FolderRecord, ListedRecord};

use crate::folder::{cone_verb_error, run_cone_verb, unknown_zone_report, zone_merge_paths};
use verbs::folder::folder_error_report;
use verbs::config::Config;
use crate::lock::folder_wait;
use verbs::report::Report;
use crate::shell::ShellContext;
use crate::with_op_log;

pub fn run_folder_narrow(context: &ShellContext, config: &Config, cwd: &Path, path: &Path) -> Report {
    run_cone_verb(
        context,
        cwd,
        path,
        "narrow",
        &|git, folder| {
            let kind = match &folder.record {
                ListedRecord::Folder(record) => Some(&record.kind),
                ListedRecord::Checkout(_) => None,
            };
            let paths = match &folder.record {
                ListedRecord::Folder(FolderRecord { kind: FolderKind::Zone, zone, .. }) => {
                    let merge =
                        read_zone_merge(&System, &folder.git_dir).map_err(|error| folder_error_report("narrow", &error))?;
                    let partners = merge.map(|merge| merge.partners).unwrap_or_default();
                    let partners: Vec<String> = partners.into_iter().map(|partner| partner.zone).collect();
                    zone_merge_paths(config, zone, &partners)
                        .map_err(|unknown| unknown_zone_report(&unknown, config))?
                }
                _ => Vec::new(),
            };
            with_op_log(git, &folder.common, |log| {
                narrow_waiting(git, log, &System, &folder.toplevel, &paths, folder_wait(context.folders_wait))
            })
            .map_err(|error| cone_verb_error("narrow", &error, &folder.toplevel, kind))
        },
    )
}
