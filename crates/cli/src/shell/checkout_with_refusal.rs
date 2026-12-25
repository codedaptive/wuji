use verbs::args::{usage_report, UsageError};
use verbs::report::Report;
use wuji_types::ListedRecord;

use crate::args::ParsedArgs;

pub(crate) fn checkout_with_refusal(args: &ParsedArgs, record: &ListedRecord) -> Option<Report> {
    let words = &args.rest[..args.dash_dash.unwrap_or(args.rest.len())];
    let partners = args.verb.usage.contains("[--with ")
        && words.iter().any(|word| word == "--with" || word.starts_with("--with="));
    match record {
        ListedRecord::Checkout(_) if partners => Some(usage_report(&UsageError {
            verb: Some(args.verb.name.to_string()),
            reason: "a checkout has no partners; --with is not a checkout verb".to_string(),
            json: args.json,
        })),
        ListedRecord::Checkout(_) | ListedRecord::Folder(_) => None,
    }
}
