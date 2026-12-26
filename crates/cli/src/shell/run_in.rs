use std::path::Path;

use gitio::Git;
use wuji_api::{FileSystem, GitRepo};
use wuji_system::System;

use super::{
    checkout_with_refusal, dispatch, fill_repeat, floor_command, git_floor, left_old_lines, moves_store,
    runs_on_defaults, with_own_usage, ShellContext, ShellIo,
};
use crate::args::{folder_sub_verb, parse_args, FolderSub, ParsedArgs};
use crate::config_toml::read_merge_toml;
use verbs::args::usage_report;
use verbs::config::{config_path, default_config, load_config, protected_refs};
use verbs::context::{actor_for, context_report, repository_error, repository_report, FolderContext};
use crate::moot::{facts_from_context, RUN_FACTS};
use verbs::report::Report;

pub(crate) fn run_in(argv: &[String], cwd: &Path, io: &ShellIo) -> (Report, bool) {
    match parse_args(argv) {
        Err(error) => (with_own_usage(usage_report(&error), argv, cwd, io.read_folder), error.json),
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
                                let _ = RUN_FACTS.set(facts_from_context(&context));
                                let mut report = dispatch(&context, cwd);
                                if let Some(config) = &context.config {
                                    report.lines.extend(config.merge.diagnostics());
                                }
                                report
                            },
                        );
                        report.lines.extend(left_old_lines(&left_old));
                        report
                    },
                );
            (fill_repeat(with_own_usage(report, argv, cwd, io.read_folder), argv), json)
        }
    }
}

fn shell_context(args: ParsedArgs, cwd: &Path, io: &ShellIo) -> Result<ShellContext, Report> {
    let verb = args.verb.name;
    let mut folder: Option<FolderContext> = None;
    let slot = &mut folder;
    let actor = actor_for(args.verb, args.actor.as_deref(), move || {
        let read = (io.read_folder)(cwd).map_err(|error| context_report(verb, &error))?;
        Ok(&slot.insert(read).record)
    })?;
    if let Some(refusal) = folder.as_ref().and_then(|folder| checkout_with_refusal(&args, &folder.record)) {
        return Err(refusal);
    }
    let load = |common: &Path| {
        let path = config_path(common);
        let defaults = (matches!(System.entry(&path), Ok(None))
            && runs_on_defaults(&args, folder.as_ref(), cwd, io.read_folder))
        .then(default_config);
        load_config(&System, verb, common, &path.with_extension("toml"), read_merge_toml(common), defaults)
    };
    let config = match (args.verb.needs_config, &folder) {
        (false, _) => None,
        (true, Some(folder)) => Some(load(&folder.common)?),
        (true, None) => {
            let common = Git::new(cwd).common_dir().map_err(|error| {
                let error = repository_error(cwd, error);
                match reads_folder_context(&args) {
                    true => context_report(verb, &error),
                    false => repository_report(verb, &error),
                }
            })?;
            Some(load(&common)?)
        }
    };
    let protected = match &config {
        Some(config) => match land::read_guard_file(&Git::new(cwd), &System) {
            Ok(Some(file)) => protected_refs(config, &file.protected),
            _ => protected_refs(config, &[]),
        },
        None => Vec::new(),
    };
    Ok(ShellContext { args, actor, folder, config, protected, folders_wait: io.folders_wait })
}

fn reads_folder_context(args: &ParsedArgs) -> bool {
    match args.verb.name {
        "snapshot" | "commit-files" => true,
        "folder" => matches!(
            folder_sub_verb(&args.rest),
            Ok(FolderSub::Widen
                | FolderSub::Narrow
                | FolderSub::Attempts
                | FolderSub::Drop
                | FolderSub::Keep
                | FolderSub::Release)
        ),
        _ => false,
    }
}
