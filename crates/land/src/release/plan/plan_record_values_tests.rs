use wuji_types::Oid;

use super::{plan_record_values, RecordFields, RecordStep, RunEnding};
use crate::release::policy::LineVersion;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const P: &str = "9999999999999999999999999999999999999999";

fn fields(version: bool, policy: bool, remotes: &[&str], starts: &[(&str, &str)], step: RecordStep) -> RecordFields {
    RecordFields {
        version: version.then_some(LineVersion { major: 1, minor: 3 }),
        policy_commit: policy.then(|| Oid::parse(P).unwrap()),
        remotes: remotes.iter().map(|r| r.to_string()).collect(),
        starts: starts.iter().map(|(role, id)| (role.to_string(), Oid::parse(id).unwrap())).collect(),
        step,
        ending: None,
        finishes: None,
    }
}

#[test]
fn plan_record_values_writes_the_record_form() {
    let write = fields(true, true, &["origin", "backup"], &[("develop", A), ("candidate", B)], RecordStep::Write);
    let refused = RecordFields { ending: Some(RunEnding::Refused), ..fields(false, false, &[], &[], RecordStep::End) };
    let finishing = RecordFields {
        ending: Some(RunEnding::AlreadyOpen),
        finishes: Some("op-3".to_string()),
        ..fields(true, true, &["origin"], &[("develop", A)], RecordStep::End)
    };
    let ended = |ending| RecordFields { ending: Some(ending), ..fields(false, false, &[], &[], RecordStep::End) };
    let develop = format!("develop={A}");
    let candidate = format!("candidate={B}");
    let rows: Vec<(&str, RecordFields, Vec<(&str, &str)>)> = vec![
        ("a write record", write, vec![
            ("release.version", "1.3"), ("release.policy", P), ("release.remote", "origin"),
            ("release.remote", "backup"), ("release.start", &develop),
            ("release.start", &candidate), ("release.step", "write"),
        ]),
        ("a refusal before anything was settled", refused, vec![("release.step", "end"), ("release.ending", "refused")]),
        ("an AlreadyOpen end finishing a plan", finishing, vec![
            ("release.version", "1.3"), ("release.policy", P), ("release.remote", "origin"),
            ("release.start", &develop), ("release.step", "end"), ("release.ending", "already-open"),
            ("release.finishes", "op-3"),
        ]),
        ("opened", ended(RunEnding::Opened), vec![("release.step", "end"), ("release.ending", "opened")]),
        ("dry run", ended(RunEnding::DryRun), vec![("release.step", "end"), ("release.ending", "dry-run")]),
        ("stopped", ended(RunEnding::Stopped), vec![("release.step", "end"), ("release.ending", "stopped")]),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(_, fields, want)| {
            let want: Vec<(String, String)> = want.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
            plan_record_values(fields) != want
        })
        .map(|(name, ..)| name.to_string())
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
