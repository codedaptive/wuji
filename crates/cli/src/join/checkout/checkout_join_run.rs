use verbs::context::FolderContext;
use verbs::report::Report;
use wuji_types::CheckoutRecord;

use crate::args::no_arguments_report;
use crate::join::RequestRun;
use crate::save::checkout_run_for;
use crate::shell::ShellContext;

pub(crate) fn checkout_join_run<'a>(
    context: &'a ShellContext,
    folder: &'a FolderContext,
    record: &CheckoutRecord,
    verb: &str,
) -> Result<RequestRun<'a>, Report> {
    if let Some(usage) = no_arguments_report(verb, &context.args.rest, context.args.json) {
        return Err(usage);
    }
    let run = checkout_run_for(context, folder, record, verb)?;
    let git = run.git.clone().with_merge_rules(run.config.merge_rules());
    Ok(RequestRun { git, ..run })
}
