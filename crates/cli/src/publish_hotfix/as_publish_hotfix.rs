use wuji_types::Oid;

use crate::landing::PUBLISH_AGAIN;
use verbs::report::Report;

pub(crate) fn as_publish_hotfix(mut report: Report, hotfix: &Oid) -> Report {
    report.verb = "publish-hotfix".to_string();
    report.next = report
        .next
        .replace("ccwuji publish --no-push --actor <name>", &format!("ccwuji publish-hotfix {hotfix} --no-push --actor <name>"))
        .replace(PUBLISH_AGAIN, &format!("ccwuji publish-hotfix {hotfix} --actor <name>"));
    report
}
