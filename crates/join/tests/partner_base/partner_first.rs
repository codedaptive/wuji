// codechi:test zit
use super::commit_tree::committer;
use super::support::*;
use oplog_memory::LogMemory;
use std::path::PathBuf;
use wuji_api::{FileSystem, GitObjects, GitRefs, LogOps};
use wuji_types::{BaseJoinAnswer, JoinAnswer, PartnerFiles, RequestBase, ResolvedBase};

#[test]
fn resolved_member_joined_again_with_the_same_inputs_answers_partner_first_until_the_partner_joins() {
    let s = Scenario::new(true);
    let log = LogMemory::new(&s.f.git);
    let current = s.f.commit(&[("shared", b"partner change\n"), ("partner", b"p1\n")], Some(&s.p1), "partner advance\n");
    s.f.update(P1_REF, &current);
    assert!(matches!(s.f.join(&log, &s.base), BaseJoinAnswer::Plain(JoinAnswer::Conflicted { commit, files, .. })
        if commit == s.request && files == vec![PathBuf::from("shared")]));
    let tree = s.f.tree(&[("shared", b"resolved\n"), ("zone", b"own\n"), ("partner", b"p1\n")]);
    assert!(matches!(s.f.resolve(&log, &tree), (JoinAnswer::FilesWritten { .. }, None)));
    s.f.write_folder_file("shared", b"resolved\n");
    let (answer, answered) = s.f.resolve(&log, &tree);
    assert!(matches!(answer, JoinAnswer::Rebased { .. }));
    let Some(ResolvedBase { base: new_base, .. }) = answered else { panic!("expected resolved base") };
    assert_eq!(new_base.partners, vec![partner("p1", &current)]);
    let refs = s.f.refs();
    let count = log.read_valued_log().unwrap().records.len();
    let expected = BaseJoinAnswer::PartnerFirst {
        partners: vec![PartnerFiles { zone: "p1".into(), request: None, files: vec![PathBuf::from("shared")] }],
    };
    for _ in 0..2 {
        assert_eq!(s.f.join(&log, &new_base), expected);
        assert_eq!(s.f.refs(), refs);
        assert_eq!(log.read_valued_log().unwrap().records.len(), count);
        assert!(!s.f.state_exists());
        assert_eq!(s.f.files.read(&top().join("shared")).unwrap(), Some(b"resolved\n".to_vec()));
    }
    let zone2 = s.f.commit_tree(
        &s.f.tree(&[("shared", b"partner change\n"), ("zone", b"zone\n"), ("partner", b"p1\n")]),
        &[s.zone.clone(), current], "partner joined\n", &committer(),
    );
    s.f.update(ZONE_REF, &zone2);
    let BaseJoinAnswer::Rebased { base, to, .. } = s.f.join(&log, &new_base)
        else { panic!("expected rebase onto the zone") };
    assert_eq!(base, RequestBase { base: zone2.clone(), partners: vec![] });
    let info = s.f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![zone2.clone()]);
    assert_eq!(info.tree, tree);
    assert_eq!(s.f.git.read_ref(REQUEST_REF).unwrap(), Some(to.clone()));
    assert_eq!(s.f.git.read_ref(ZONE_REF).unwrap(), Some(zone2.clone()));
    assert_eq!(s.f.join(&log, &base), BaseJoinAnswer::Plain(JoinAnswer::FastForwarded {
        zone_ref: ZONE_REF.into(), from: zone2, to: to.clone(),
    }));
    assert_eq!(s.f.git.read_ref(ZONE_REF).unwrap(), Some(to));
}

#[test]
fn unchanged_case_replay_conflicting_on_a_partner_file_answers_partner_first_at_once() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("shared", b"base\n")], None, "root\n");
    let zone = f.commit(&[("shared", b"base\n"), ("zone", b"zone\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[("shared", b"partner\n")], Some(&root), "partner\n");
    f.update(P1_REF, &p1);
    let base = f.merge(&zone, &[partner("p1", &p1)]);
    let request = f.commit(&[("shared", b"request\n"), ("zone", b"zone\n"), ("own", b"own\n")],
        Some(&base.base), "own\n");
    f.place(&zone, &request);
    let refs = f.refs();
    let count = log.read_valued_log().unwrap().records.len();
    assert_eq!(f.join(&log, &base), BaseJoinAnswer::PartnerFirst {
        partners: vec![PartnerFiles { zone: "p1".into(), request: None, files: vec![PathBuf::from("shared")] }],
    });
    assert_eq!(f.refs(), refs);
    assert_eq!(log.read_valued_log().unwrap().records.len(), count);
    assert!(!f.state_exists());
}
