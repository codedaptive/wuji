//! join_names: the `--with` partners of a `ccwuji join` line, read and checked before its setup and before any git.
//! Tested by join_names_tests.rs.

use wuji_types::PartnerName;

use super::parse_join_args;
use crate::args::check_partner_names;
use crate::folder::{first_unknown_zone, unknown_zone_report};
use verbs::args::{usage_report, UsageError};
use verbs::report::Report;
use crate::shell::ShellContext;

/// parse_join_args over the line's words, then, in a folder, check_partner_names against its record's zone (with no
/// folder, request_run_for refuses next). Either refusal is usage_report for join with its reason. Then, as
/// `folder request --with` refuses them, first_unknown_zone over the partners' zones in the order given: its answer is
/// unknown_zone_report (exit 3) under join's verb. Partners read from the record later are not checked here.
pub(crate) fn join_names(context: &ShellContext) -> Result<Vec<PartnerName>, Report> {
    let args = &context.args;
    let usage = |reason| usage_report(&UsageError { verb: Some("join".to_string()), reason, json: args.json });
    let names = parse_join_args(&args.rest).map_err(usage)?;
    if let Some(folder) = &context.folder {
        check_partner_names(&folder.record.zone, &names).map_err(usage)?;
    }
    if let Some(config) = &context.config {
        if let Some(unknown) = first_unknown_zone(config, names.iter().map(|name| name.zone.as_str())) {
            return Err(Report { verb: "join".to_string(), ..unknown_zone_report(unknown, config) });
        }
    }
    Ok(names)
}
