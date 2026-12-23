use std::path::Path;

use crate::with_op_log;
use crate::args::CutPartner;
use folders::{clone_build_dirs, make_request_folder_waiting, read_recorded_base, RequestPartner};
use gitio::Git;
use oplog::{KillPidProbe, LockName};
use wuji_system::System;
use wuji_types::BuildDirClone;

use super::{
    add_partners_part, build_output_json, build_output_lines, cut_on_partners, folder_error_report,
    folder_made_report, folder_setup_for, zone_folder_of,
};
use crate::config::Config;
use crate::context::{repository_error, repository_report};
use crate::lock::{folder_wait, locked_act_waiting};
use crate::opkey::op_key;
use crate::report::{failure_report, with_settled, OutValue, Report};
use crate::shell::ShellContext;

const VERB: &str = "folder";

#[allow(clippy::too_many_arguments)]
pub fn run_folder_request(
    context: &ShellContext,
    config: &Config,
    cwd: &Path,
    zone: &str,
    request: &str,
    path: &Path,
    paths: &[String],
    partners: &[CutPartner],
) -> Report {
    let git = Git::new(cwd).with_merge_rules(config.merge_rules());
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report(VERB, &repository_error(cwd, error)),
    };
    let path = cwd.join(path);
    let key = op_key(context.args.key.as_deref(), "folder-request", &path, &[]);
    let lock = LockName::Join(zone.to_string());
    locked_act_waiting(&git, &common, &lock, &key, context.join_wait(), &KillPidProbe, VERB, None, || {
        let setup = folder_setup_for(&git, path.clone(), config, &context.actor);
        let (record, as_zone, settled) = with_op_log(&git, &common, |log| {
            if partners.is_empty() {
                let made = make_request_folder_waiting(&setup, log, zone, request, paths, folder_wait(context.folders_wait));
                Ok((made.map_err(|error| folder_error_report("request", &error))?, Vec::new(), Vec::new()))
            } else {
                cut_on_partners(&setup, log, config, zone, request, paths, partners, context.folders_wait)
            }
        })?;
        let clones = if config.build_dirs.is_empty() {
            Vec::new()
        } else {
            match zone_folder_of(&git, zone) {
                Ok(parent) => clone_build_dirs(&System, &parent, &path, &config.build_dirs),
                Err(why) => config
                    .build_dirs
                    .iter()
                    .map(|dir| BuildDirClone::Refused { dir: dir.clone(), why: why.clone() })
                    .collect(),
            }
        };
        let mut report = folder_made_report("request", &path, &record);
        if !partners.is_empty() {
            add_partners_part(&mut report, zone, partners, &recorded_partners(&git, &path)?, &as_zone);
        }
        report.lines.extend(build_output_lines(&clones));
        report.fields.push(("build_output".to_string(), OutValue::Raw(build_output_json(&clones))));
        match partners.is_empty() {
            true => Ok(report),
            false => Ok(with_settled(report, &settled, "zone")),
        }
    })
    .unwrap_or_else(|report| report)
}

fn recorded_partners(git: &Git, path: &Path) -> Result<Vec<RequestPartner>, Report> {
    let folder = path.display();
    let unread = |why: String| failure_report(VERB, &format!("ccwuji folder request: the record of {folder}: {why}"));
    let git_dir = git.git_dir(path).map_err(|error| unread(error.to_string()))?;
    let recorded = read_recorded_base(&System, &git_dir).map_err(|error| unread(error.to_string()))?;
    recorded.map(|recorded| recorded.partners).ok_or_else(|| unread("no record".to_string()))
}
