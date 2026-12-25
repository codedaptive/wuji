// codechi:test zit
use crate::fixture::{fix, without, Fixture, SQUASH_REF, ZONE_REF};
use join_memory::JoinMemory;
use oplog_memory::LogMemory;
use wuji_api::{FileSystem, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::SquashPartAnswer;

#[test]
fn not_joined_refuses_without_and_fix_without_writes() {
    for is_fix in [false, true] {
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let join = JoinMemory::new(&fx.git);
        let one = fx.commit(&fx.base, "one", "one\n", "one");
        fx.set_ref(ZONE_REF, &one);
        if is_fix { fx.squash(&log, &join); }
        let prior = fx.git.read_ref(SQUASH_REF).unwrap();
        let records = log.read_op_log().unwrap().records;
        let part = if is_fix { fix("missing") } else { without(&["missing"]) };
        assert_eq!(fx.part(&log, &join, &part), SquashPartAnswer::NotJoined { request: "missing".into() });
        assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(one));
        assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), prior);
        assert_eq!(log.read_op_log().unwrap().records, records);
    }
}

#[test]
fn fix_requires_an_unpublished_squash_without_writes() {
    for published in [false, true] {
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let join = JoinMemory::new(&fx.git);
        let one = fx.commit(&fx.base, "one", "one\n", "one");
        fx.set_ref(ZONE_REF, &one);
        if published {
            let squash = fx.squash(&log, &join);
            fx.set_ref("refs/heads/main", &squash.commit);
        }
        let prior = fx.git.read_ref(SQUASH_REF).unwrap();
        let records = log.read_op_log().unwrap().records;
        assert_eq!(fx.part(&log, &join, &fix("one")), SquashPartAnswer::NoSquashOut);
        assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(one));
        assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), prior);
        assert_eq!(log.read_op_log().unwrap().records, records);
    }
}

#[test]
fn squash_in_landing_is_refused_without_writes() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let one = fx.commit(&fx.base, "one", "one\n", "one");
    fx.set_ref(ZONE_REF, &one);
    let squash = fx.squash(&log, &join);
    fx.set_ref("refs/heads/integration", &squash.commit);
    let state = format!("{{\"origin_at_start\":\"{}\",\"landings\":[{{\"change_id\":\"{}\",\"zone\":\"land\",\"squash\":\"{}\",\"integration\":\"{}\"}}]}}\n", fx.base, squash.change_id, squash.commit, squash.commit);
    fx.fs.write_whole(&fx.git.common_dir().unwrap().join("wuji/landing.json"), state.as_bytes()).unwrap();
    let records = log.read_op_log().unwrap().records;
    assert_eq!(fx.part(&log, &join, &fix("one")), SquashPartAnswer::Landing { commit: squash.commit.clone(), change_id: squash.change_id });
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(one));
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit));
    assert_eq!(log.read_op_log().unwrap().records, records);
}

#[test]
fn merge_in_zone_is_refused_without_writes() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let one = fx.commit(&fx.base, "one", "one\n", "one");
    let other = fx.commit(&fx.base, "other", "other\n", "other");
    let tree = fx.git.tree_of(&one).unwrap();
    let merge = fx.git.commit_tree(&tree, &[one, other], "merge\n", None, None).unwrap();
    fx.set_ref(ZONE_REF, &merge);
    let records = log.read_op_log().unwrap().records;
    assert_eq!(fx.part(&log, &join, &without(&["other"])), SquashPartAnswer::MergeInZone { commit: merge.clone() });
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(merge));
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
    assert_eq!(log.read_op_log().unwrap().records, records);
}

#[test]
fn fix_with_source_not_in_zone_is_refused_without_writes() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let source = fx.commit(&fx.base, "source", "source\n", "source");
    fx.set_ref(ZONE_REF, &source);
    let squash = fx.squash(&log, &join);
    let other = fx.commit(&fx.base, "other", "other\n", "fix");
    fx.set_ref(ZONE_REF, &other);
    let records = log.read_op_log().unwrap().records;
    assert_eq!(fx.part(&log, &join, &fix("fix")), SquashPartAnswer::SourceNotInZone { squash_of: source });
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(other));
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit));
    assert_eq!(log.read_op_log().unwrap().records, records);
}
