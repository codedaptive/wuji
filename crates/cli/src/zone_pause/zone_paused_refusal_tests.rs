// codechi:test zit
//! zone_paused_refusal: exit 3, outcome zone-paused, the paused line then the verb's own, owner the zone's
//! coordinator, the caller's next and the paused_folder member (SPEC-cli 06, 03).
//! Unit tests: zone_paused_refusal is pure.

use std::path::Path;

use super::zone_paused_refusal;
use crate::report::{ExitCode, OutValue};

#[test]
fn zone_paused_refusal_names_the_zone_its_folder_and_the_next_step() {
    let next = "cd /w/zone-a, then ccwuji resolve --actor <name>";
    let report = zone_paused_refusal("squash", "a", Path::new("/w/zone-a"), "nothing was squashed", next);
    assert_eq!(report.verb, "squash");
    assert_eq!(report.exit, ExitCode::Refused);
    assert_eq!(report.outcome, "zone-paused");
    assert_eq!(
        report.lines,
        vec![
            "zone a is paused in /w/zone-a: after-publish left its replay onto origin conflicted".to_string(),
            "nothing was squashed".to_string(),
        ]
    );
    assert_eq!(report.owner.as_deref(), Some("the zone's coordinator"));
    assert_eq!(report.next, "cd /w/zone-a, then ccwuji resolve --actor <name>");
    assert_eq!(report.fields, vec![("paused_folder".to_string(), OutValue::Text("/w/zone-a".to_string()))]);
}
