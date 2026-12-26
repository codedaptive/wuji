use folders::Folders;
use gitio::Git;
use verbs::context::FolderContext;
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::{Holder, Report};
use wuji_api::{FoldersOps, LogOps};
use wuji_system::System;
use wuji_types::CheckoutRecord;

use super::{checkout_need_paths, need_error_report, need_report, read_need_paths};
use crate::lock::{folder_wait, wait_notice};
use crate::moot::note_recovered;
use crate::save::checkout_lock;
use crate::shell::ShellContext;
use crate::status::NO_WORK_NEXT;
use crate::with_op_log;

const VERB: &str = "need";

pub(crate) fn run_checkout_need(context: &ShellContext, folder: &FolderContext, record: &CheckoutRecord) -> Report {
    act(context, folder, record).unwrap_or_else(|report| report)
}

fn act(context: &ShellContext, folder: &FolderContext, record: &CheckoutRecord) -> Result<Report, Report> {
    let args = &context.args;
    let git = Git::new(&folder.toplevel);
    let whole_tree = |path: &String| checkout_need_paths(std::slice::from_ref(path)) == ["."];
    let inside: Vec<String> = args.rest.iter().filter(|path| !whole_tree(path)).cloned().collect();
    if !inside.is_empty() {
        read_need_paths(&git, &folder.toplevel, &inside, Holder::Checkout)?;
    }
    let clean = checkout_need_paths(&args.rest);
    let lock = checkout_lock(record);
    let key = op_key(args.key.as_deref(), VERB, &folder.toplevel, &[]);
    with_op_log(&git, &folder.common, |log| {
        note_recovered(locked_act_waiting(log, &lock, &key, context.join_wait(), &wait_notice, VERB, None, || {
            need(context, &git, log, folder, &clean)
        }))
    })
}

fn need<L: LogOps>(
    context: &ShellContext,
    git: &Git,
    log: &L,
    folder: &FolderContext,
    clean: &[String],
) -> Result<Report, Report> {
    let folders = Folders::new(git, log, &System);
    let held = folders
        .read_checkout_record(&folder.git_dir)
        .map_err(|error| need_error_report(&error, &folder.toplevel, Holder::Checkout))?
        .map_or_else(Vec::new, |record| record.paths);
    folders
        .need_checkout_waiting(&folder.toplevel, clean, folder_wait(context.folders_wait))
        .map_err(|error| need_error_report(&error, &folder.toplevel, Holder::Checkout))?;
    let added: Vec<String> = clean.iter().filter(|path| !held.contains(path)).cloned().collect();
    Ok(need_report(clean, &added, &[], NO_WORK_NEXT.to_string()))
}
