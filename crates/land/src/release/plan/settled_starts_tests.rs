use wuji_types::Oid;

use super::{settled_starts, IdSource, LineRole, PinnedRole, UnfinishedPlan};

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn pin(role: &str, c: char, source: IdSource) -> PinnedRole {
    PinnedRole { role: role.to_string(), id: id(c), source }
}

fn plan(starts: &[(&str, char)]) -> UnfinishedPlan {
    UnfinishedPlan {
        op_id: "op-plan".to_string(),
        at: 1700,
        policy_commit: id('9'),
        remotes: vec!["origin".to_string()],
        starts: starts.iter().map(|(role, c)| (role.to_string(), id(*c))).collect(),
    }
}

#[test]
fn settled_starts_are_the_ids_known_before_any_branch_is_read() {
    let roles = ["develop", "candidate"].map(|role| LineRole { role: role.to_string(), branch: format!("{role}-1.3.x") });
    let given = [pin("develop", 'a', IdSource::Given), pin("candidate", 'b', IdSource::Given)];
    let part_given = [pin("develop", 'a', IdSource::Given), pin("candidate", 'c', IdSource::NewInRun)];
    let defaults = ["develop", "candidate"].map(|role| pin(role, 'c', IdSource::NewInRun));
    let at_base = ["develop", "candidate"].map(|role| pin(role, 'f', IdSource::Base { branch: "develop".to_string() }));
    let whole = plan(&[("candidate", 'e'), ("develop", 'd')]);
    let partial = plan(&[("develop", 'd')]);
    let kept = IdSource::UnfinishedPlan { at: 1700 };
    let rows = [
        ("given ids are taken from --from", Some(&given[..]), None, None,
            Some(vec![pin("develop", 'a', IdSource::Given), pin("candidate", 'b', IdSource::Given)])),
        ("given ids win over a plan", Some(&given[..]), Some(&whole), Some(&defaults[..]),
            Some(vec![pin("develop", 'a', IdSource::Given), pin("candidate", 'b', IdSource::Given)])),
        ("a role named by --from is Given; a defaulted role keeps its default's source", Some(&part_given[..]), None, Some(&defaults[..]),
            Some(vec![pin("develop", 'a', IdSource::Given), pin("candidate", 'c', IdSource::NewInRun)])),
        ("a plan's ids are kept by role, not by order", None, Some(&whole), Some(&defaults[..]),
            Some(vec![pin("develop", 'd', kept.clone()), pin("candidate", 'e', kept.clone())])),
        ("a role the plan lacks takes the default", None, Some(&partial), Some(&defaults[..]),
            Some(vec![pin("develop", 'd', kept.clone()), pin("candidate", 'c', IdSource::NewInRun)])),
        ("a role the plan lacks starts at base when its default does", None, Some(&partial), Some(&at_base[..]),
            Some(vec![pin("develop", 'd', kept), pin("candidate", 'f', IdSource::Base { branch: "develop".to_string() })])),
        ("a role the plan lacks with no default settles nothing", None, Some(&partial), None, None),
        ("defaults alone settle nothing before the read", None, None, Some(&defaults[..]), None),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, given, plan, defaults, want)| {
            let got = settled_starts(&roles, given, plan, defaults);
            (got != want).then(|| format!("{name}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
