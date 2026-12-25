// codechi:test zut
use super::PushPlan;
use crate::Oid;

fn plan(kind: &str, refname: &str, kept: Option<&str>) -> PushPlan {
    PushPlan {
        kind: kind.to_string(),
        refname: refname.to_string(),
        tip: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
        kept: kept.map(str::to_string),
    }
}

#[test]
fn push_plan_equal_when_every_field_matches() {
    let kept = Some("refs/wuji-kept/a");
    assert_eq!(plan("push", "refs/heads/a", kept), plan("push", "refs/heads/a", kept));
}

#[test]
fn push_plan_differs_when_kept_is_some_against_none() {
    assert_ne!(plan("push", "refs/heads/a", Some("refs/wuji-kept/a")), plan("push", "refs/heads/a", None));
}

#[test]
fn push_plan_differs_on_kind_and_refname() {
    let base = plan("push", "refs/heads/a", None);
    for (row, other) in [
        ("kind", plan("save-push", "refs/heads/a", None)),
        ("refname", plan("push", "refs/heads/b", None)),
    ] {
        assert_ne!(base, other, "{row}");
    }
}
