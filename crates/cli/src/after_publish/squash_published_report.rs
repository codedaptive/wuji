use wuji_types::Oid;

use crate::landing::landing_refusal;
use verbs::report::{next_word, OutValue, Report};

pub(crate) fn squash_published_report(published: &[(String, Oid)]) -> Report {
    let mut lines = Vec::new();
    let mut commands = Vec::new();
    let mut entries = Vec::new();
    for (zone, commit) in published {
        lines.push(format!("zone {zone}'s squash {commit} is on origin: --move replays only after a hotfix"));
        commands.push(format!("ccwuji after-publish {}", next_word(zone)));
        entries.push(OutValue::Object(vec![
            ("zone".into(), OutValue::Text(zone.clone())),
            ("commit".into(), OutValue::Text(commit.to_string())),
        ]));
    }
    let mut report = landing_refusal("after-publish", lines, "the caller", commands.join(", then "));
    report.fields = vec![("squash_published".into(), OutValue::List(entries))];
    report
}
