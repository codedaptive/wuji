//! as_publish_hotfix: a report publish's own report pieces gave, told as publish-hotfix's, so its refusals read as
//! publish's do without a copy of their words (SPEC-cli 06: EvidenceMissing and OriginUnevidenced "as publish's").

use wuji_types::Oid;

use crate::landing::PUBLISH_AGAIN;
use crate::report::Report;

/// The verb becomes publish-hotfix, and in `next` publish's repeat (`ccwuji publish --actor <name>`, and its
/// --no-push form) becomes the same repeat of publish-hotfix for `hotfix`, with the same push setting. Everything
/// else is kept as given.
pub(crate) fn as_publish_hotfix(mut report: Report, hotfix: &Oid) -> Report {
    report.verb = "publish-hotfix".to_string();
    report.next = report
        .next
        .replace("ccwuji publish --no-push --actor <name>", &format!("ccwuji publish-hotfix {hotfix} --no-push --actor <name>"))
        .replace(PUBLISH_AGAIN, &format!("ccwuji publish-hotfix {hotfix} --actor <name>"));
    report
}
