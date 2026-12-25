use wuji_types::Oid;

use super::{policy_changed, ReleaseOutcome, UnfinishedPlan};

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

#[test]
fn policy_changed_refuses_a_plan_under_another_policy() {
    let plan = UnfinishedPlan {
        op_id: "op-1".to_string(),
        at: 100,
        policy_commit: id('1'),
        remotes: names(&["origin", "backup"]),
        starts: vec![("develop".to_string(), id('a'))],
    };
    let changed = |commit: char, remotes: &[&str]| ReleaseOutcome::PolicyChanged {
        planned_commit: id('1'),
        planned_remotes: names(&["origin", "backup"]),
        commit: id(commit),
        remotes: names(remotes),
    };
    let rows: [(&str, Option<&UnfinishedPlan>, bool, char, &[&str], Option<ReleaseOutcome>); 5] = [
        ("no plan logged", None, false, '2', &["origin"], None),
        ("same commit and remote order", Some(&plan), false, '1', &["origin", "backup"], None),
        ("changed commit", Some(&plan), false, '2', &["origin", "backup"], Some(changed('2', &["origin", "backup"]))),
        ("changed remote order", Some(&plan), false, '1', &["backup", "origin"], Some(changed('1', &["backup", "origin"]))),
        ("--policy-at given lets it through", Some(&plan), true, '2', &["backup"], None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(_, plan, given, commit, remotes, want)| policy_changed(*plan, *given, &id(*commit), &names(remotes)) != *want)
        .map(|(name, ..)| name.to_string())
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
