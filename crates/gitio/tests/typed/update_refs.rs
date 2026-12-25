// codechi:test zit
use wuji_api::GitRefs;
use crate::fixture::{commit, repo, set_ref, tree};
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

#[test]
fn update_refs() {
    crate::rows([
        ("delete must not exist", "delete"),
        ("repeated ref", "repeated"),
        ("outside refs", "outside"),
        ("create with absent old", "absent"),
        ("create with zero old", "zero"),
    ], |case| {
        let r = repo();
        let t = tree(&r.git, &[]);
        let base = commit(&r.git, &t, &[], "base");
        let tip = commit(&r.git, &t, std::slice::from_ref(&base), "tip");
        let zero = Oid::parse("0000000000000000000000000000000000000000").unwrap();
        let existing = "refs/heads/existing";
        let created = "refs/heads/created";
        set_ref(&r.git, existing, &base);
        let valid = RefUpdate { refname: existing.into(), old: Some(base.clone()), new: tip.clone() };
        let request = match case {
            "delete" => vec![valid, RefUpdate { refname: created.into(), old: None, new: zero }],
            "repeated" => vec![valid.clone(), valid],
            "outside" => vec![valid, RefUpdate { refname: "outside".into(), old: None, new: tip.clone() }],
            "zero" => vec![RefUpdate { refname: created.into(), old: Some(zero), new: tip.clone() }],
            _ => vec![RefUpdate { refname: created.into(), old: None, new: tip.clone() }],
        };
        let answer = r.git.update_refs(&request);
        let expected = if case == "absent" || case == "zero" {
            assert_eq!(answer.unwrap(), UpdateRefsOutcome::Updated);
            vec![(tip, created.to_string()), (base, existing.to_string())]
        } else {
            assert_eq!(answer.unwrap_err().code, None);
            vec![(base, existing.to_string())]
        };
        assert_eq!(r.git.list_refs("refs/").unwrap(), expected);
    });
}
