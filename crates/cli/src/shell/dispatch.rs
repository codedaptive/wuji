use std::path::Path;

use super::ShellContext;
use crate::absorb::run_absorb;
use crate::add_release::run_add_release;
use crate::after_publish::run_after_publish;
use crate::back_out::run_back_out;
use crate::backup::{run_backup, run_restore_backup};
use crate::bisect::run_bisect;
use crate::commit_files::run_commit_files;
use crate::config_toml::run_config_relocate;
use crate::disk::run_disk;
use crate::folder::run_folder;
use crate::guard::run_guard;
use crate::guard_hook::run_guard_hook;
use crate::init::run_init;
use crate::install::{run_install, run_uninstall};
use crate::join::run_join;
use crate::land::run_land;
use crate::log::run_log;
use crate::need::run_need;
use crate::overlap::run_overlap;
use crate::promote::run_promote;
use crate::publish::run_publish;
use crate::publish_hotfix::run_publish_hotfix;
use crate::push::run_push;
use crate::releases::run_releases;
use verbs::report::{failure_report, Report};
use crate::rereview::run_rereview;
use crate::resolve::run_resolve;
use crate::restore::run_restore;
use crate::save::{run_save, run_snapshot};
use crate::save_push::run_save_push;
use crate::squash::run_squash;
use crate::stats::run_stats;
use crate::status::run_status;
use crate::sweep::run_sweep;
use crate::undo::run_undo;
use crate::uninit::run_uninit;
use crate::withdraw::run_withdraw;
use crate::would_merge::run_would_merge;
use crate::zone::run_zone_set;

pub(crate) fn dispatch(context: &ShellContext, cwd: &Path) -> Report {
    match context.args.verb.name {
        "absorb" => run_absorb(context),
        "add-release" => run_add_release(context, cwd),
        "after-publish" => run_after_publish(context, cwd),
        "back-out" => run_back_out(context, cwd),
        "backup" => run_backup(context, cwd),
        "bisect" => run_bisect(context, cwd),
        "commit-files" => run_commit_files(context, cwd),
        "config-relocate" => run_config_relocate(context, cwd),
        "disk" => run_disk(context, cwd),
        "folder" => run_folder(context, cwd),
        "guard" => run_guard(context, cwd),
        "guard-hook" => run_guard_hook(context, cwd),
        "init" => run_init(&context.args, cwd),
        "install" => run_install(context, cwd),
        "join" => run_join(context),
        "land" => run_land(context, cwd),
        "log" => run_log(context, cwd),
        "need" => run_need(context),
        "overlap" => run_overlap(context, cwd),
        "promote" => run_promote(context, cwd),
        "publish" => run_publish(context, cwd),
        "publish-hotfix" => run_publish_hotfix(context, cwd),
        "push" => run_push(context, cwd),
        "releases" => run_releases(context, cwd),
        "rereview" => run_rereview(context, cwd),
        "resolve" => run_resolve(context),
        "restore" => run_restore(context, cwd),
        "restore-backup" => run_restore_backup(context, cwd),
        "save" => run_save(context),
        "save-push" => run_save_push(context),
        "snapshot" => run_snapshot(context, cwd),
        "squash" => run_squash(context, cwd),
        "stats" => run_stats(context, cwd),
        "status" => run_status(context),
        "sweep" => run_sweep(context, cwd),
        "undo" => run_undo(context),
        "uninit" => run_uninit(context, cwd),
        "uninstall" => run_uninstall(context),
        "withdraw" => run_withdraw(context, cwd),
        "would-merge" => run_would_merge(context, cwd),
        "zone" => run_zone_set(context, cwd),
        other => failure_report(other, &format!("the verb {other} is in the verb table but has no runner")),
    }
}
