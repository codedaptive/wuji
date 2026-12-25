use std::path::Path;

use gitio::Git;
use wuji_api::GitRepo;
use wuji_system::System;

use super::{dispatch, fill_repeat, floor_command, git_floor, left_old_lines, moves_store, ShellContext, ShellIo};
use crate::args::{parse_args, ParsedArgs};
use crate::config_toml::read_merge_toml;
use crate::record_for_verb;
use verbs::args::usage_report;
use verbs::config::{config_path, load_config, protected_refs};
use verbs::context::{actor_for, context_report, repository_error, repository_report};
use crate::moot::{facts_from_context, RUN_FACTS};
use verbs::report::Report;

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
        record_for_verb(verb, slot.insert(read))
    })?;
    let config = match (args.verb.needs_config, &folder) {
        (false, _) => None,
        (true, Some(folder)) => Some(load_config(
            &System,
            verb,
            &folder.common,
            &config_path(&folder.common).with_extension("toml"),
            read_merge_toml(&folder.common),
        )?),
        (true, None) => {
            let common =
                Git::new(cwd).common_dir().map_err(|error| repository_report(verb, &repository_error(cwd, error)))?;
            Some(load_config(
                &System,
                verb,
                &common,
                &config_path(&common).with_extension("toml"),
                read_merge_toml(&common),
            )?)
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
