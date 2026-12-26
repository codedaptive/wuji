// codechi:test zit
use crate::fixture::{Fixture, ACTOR};
use land::{evidence_for, missing_evidence, record_evidence};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{
    EvidenceAttachment, EvidenceEntry, EvidenceError, EvidenceFile, EvidenceGap, EvidenceRule, EvidenceStage, OpPhase,
    RecordEvidenceAnswer,
};

fn file(name: &str, bytes: &[u8]) -> EvidenceFile {
    EvidenceFile { name: name.into(), bytes: bytes.to_vec() }
}

#[test]
fn record_evidence_refuses_a_detail_with_a_line_break() {
    for detail in ["two\nlines", "two\rlines"] {
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let result = record_evidence(&fx.git, &log, "approval", &fx.base, ACTOR, detail, None);
        assert!(matches!(result, Err(EvidenceError::BadDetail { detail: ref actual }) if actual == detail), "{detail:?}: {result:?}");
        assert_eq!(fx.git.read_ref(&format!("refs/wuji/evidence/{}/approval", fx.base)).unwrap(), None, "{detail:?}");
        assert!(log.read_op_log().unwrap().records.is_empty(), "{detail:?}");
    }
}

#[test]
fn record_evidence_writes_once_and_refuses_different_repeats() {
    for (name, attached) in [("approval", None), ("ccjin-proven", Some(file("review.txt", b"ok\n")))] {
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let refname = format!("refs/wuji/evidence/{}/{name}", fx.base);
        let answer = record_evidence(&fx.git, &log, name, &fx.base, ACTOR, "reviewed", attached.as_ref()).unwrap();
        assert_eq!(answer, RecordEvidenceAnswer::Recorded { refname: refname.clone() }, "{name}");
        let record_commit = fx.git.read_ref(&refname).unwrap().unwrap();
        let commit = fx.git.commit_info(&record_commit).unwrap();
        assert!(commit.parents.is_empty(), "{name}");
        assert_eq!(commit.message, format!("evidence {name} for {}", fx.base), "{name}");
        let tree = fx.git.commit_info(&fx.base).unwrap().tree;
        let entries = evidence_for(&fx.git, &fx.base).unwrap();
        let [EvidenceEntry::Record(record)] = entries.as_slice() else { panic!("{name}: {entries:?}") };
        assert_eq!(record.name, name);
        assert_eq!(record.commit, fx.base);
        assert_eq!(record.tree, tree);
        assert_eq!(record.actor, ACTOR);
        assert_eq!(record.time, "2026-01-01T00:00:00Z");
        assert_eq!(record.detail, "reviewed");
        assert_eq!(record.file, attached.as_ref().map(|_| EvidenceAttachment { name: "review.txt".into(), size: 3 }));
        let json_id = fx.git.tree_entry(&commit.tree, Path::new("evidence.json")).unwrap().unwrap();
        let file_json = if attached.is_some() { r#"{"name":"review.txt","size":3}"# } else { "null" };
        let json = format!(
            "{{\"name\":\"{name}\",\"commit\":\"{}\",\"tree\":\"{tree}\",\"actor\":\"{ACTOR}\",\"time\":\"2026-01-01T00:00:00Z\",\"detail\":\"reviewed\",\"file\":{file_json}}}\n",
            fx.base,
        );
        assert_eq!(fx.git.object_bytes(&[json_id.clone()]).unwrap(), vec![json.into_bytes()]);
        let mut expected_files = vec![("evidence.json".to_string(), json_id)];
        let attachment = fx.git.tree_entry(&commit.tree, Path::new("attachment")).unwrap();
        if let Some(id) = attachment {
            assert!(attached.is_some());
            assert_eq!(fx.git.object_bytes(&[id.clone()]).unwrap(), vec![b"ok\n".to_vec()]);
            expected_files.push(("attachment".to_string(), id));
        } else {
            assert!(attached.is_none());
        }
        assert_eq!(commit.tree, fx.git.tree_of_files(&expected_files).unwrap(), "{name}");
        let ops = log.read_op_log().unwrap().records;
        assert_eq!(ops.iter().map(|op| op.phase).collect::<Vec<_>>(), [OpPhase::Intent, OpPhase::Done]);
        assert_eq!(ops[1].key, format!("evidence-record:{refname}:{record_commit}"));
        assert_eq!(ops[1].reason, format!("evidence {name} for {}", fx.base));
        let before_repeat_ref = fx.git.read_ref(&refname).unwrap();
        let before_repeat_ops = log.read_op_log().unwrap().records;
        let repeated = record_evidence(&fx.git, &log, name, &fx.base, "someone@else", "reviewed", attached.as_ref()).unwrap();
        assert_eq!(repeated, RecordEvidenceAnswer::AlreadyRecorded { refname: refname.clone() });
        assert_eq!(fx.git.read_ref(&refname).unwrap(), before_repeat_ref);
        assert_eq!(log.read_op_log().unwrap().records, before_repeat_ops);
        let standing = entries[0].clone();
        for (detail, different_file) in [
            ("different", attached.clone()),
            ("reviewed", Some(file("review.txt", b"different\n"))),
            ("reviewed", None),
        ] {
            if detail == "reviewed" && different_file.is_none() && attached.is_none() {
                continue;
            }
            let answer = record_evidence(&fx.git, &log, name, &fx.base, ACTOR, detail, different_file.as_ref()).unwrap();
            assert_eq!(answer, RecordEvidenceAnswer::Differs { refname: refname.clone(), standing: standing.clone() });
            assert_eq!(fx.git.read_ref(&refname).unwrap(), Some(record_commit.clone()));
            assert_eq!(log.read_op_log().unwrap().records, ops);
        }
    }
}

#[test]
fn evidence_for_lists_unreadable_records() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let garbage = format!("refs/wuji/evidence/{}/approval", fx.base);
    fx.hand_record(&garbage, "not json\n");
    let entries = evidence_for(&fx.git, &fx.base).unwrap();
    assert!(matches!(entries.as_slice(), [EvidenceEntry::Unreadable { name, refname, .. }] if name == "approval" && refname == &garbage));
    record_evidence(&fx.git, &log, "docs", &fx.base, ACTOR, "", None).unwrap();
    let original = format!("refs/wuji/evidence/{}/docs", fx.base);
    let moved = format!("refs/wuji/evidence/{}/docs", fx.other);
    fx.set_ref(&moved, fx.git.read_ref(&original).unwrap().unwrap());
    let entries = evidence_for(&fx.git, &fx.other).unwrap();
    assert!(matches!(entries.as_slice(), [EvidenceEntry::Unreadable { name, refname, .. }] if name == "docs" && refname == &moved));
}

#[test]
fn missing_evidence_finds_gaps_in_both_stages_and_alternatives() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    record_evidence(&fx.git, &log, "approval", &fx.base, ACTOR, "", None).unwrap();
    record_evidence(&fx.git, &log, "g7-passed", &fx.base, ACTOR, "", None).unwrap();
    fx.hand_record(&format!("refs/wuji/evidence/{}/ccjin-proven", fx.other), "not json\n");
    let rule = EvidenceRule {
        land: vec!["approval".into(), "ccjin-proven".into()],
        publish: vec!["ccjin-proven|g7-passed".into(), "docs".into()],
    };
    for (commit, stage, missing) in [
        (&fx.base, EvidenceStage::Land, vec!["ccjin-proven"]),
        (&fx.base, EvidenceStage::Publish, vec!["docs"]),
        (&fx.other, EvidenceStage::Land, vec!["approval", "ccjin-proven"]),
        (&fx.other, EvidenceStage::Publish, vec!["ccjin-proven|g7-passed", "docs"]),
    ] {
        let expected: Vec<_> = missing.into_iter().map(|name| EvidenceGap { commit: commit.clone(), name: name.into() }).collect();
        assert_eq!(missing_evidence(&fx.git, &rule, stage, std::slice::from_ref(commit)).unwrap(), expected);
    }
}
