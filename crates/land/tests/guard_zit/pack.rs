// codechi:test zit
use git_memory::GitMemory;
use land::{read_guard_evidence, read_guard_packs, record_evidence};
use oplog_memory::LogMemory;
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs, GitRepo};
use wuji_types::{
    guard_decide_with_packs, EvidenceRule, GuardHook, GuardVerdict, LandRefs, RefFacts, RefUpdate, UpdateRefsOutcome,
};

const ZERO: &str = "0000000000000000000000000000000000000000";

#[test]
fn pack_refs_transactions_and_non_pack_moves() {
    for (name, ref_kind, delete, mismatch) in [
        ("origin create", 0, false, false),
        ("origin delete", 0, true, false),
        ("integration create", 1, false, false),
        ("integration delete", 1, true, false),
        ("evidence create", 2, false, false),
        ("evidence delete", 2, true, false),
        ("create does not resolve to new", 0, false, true),
        ("delete is not packed at old", 1, true, true),
    ] {
        let git = GitMemory::new("/repo");
        let log = LogMemory::new(&git);
        let fs = Memory::new();
        let blob = git.write_blob(b"base\n").unwrap();
        let tree = git.tree_of_files(&[("a.txt".into(), blob)]).unwrap();
        let base = git.commit_tree(&tree, &[], "base\n", None, None).unwrap();
        let blob = git.write_blob(b"child\n").unwrap();
        let tree = git.tree_of_files(&[("a.txt".into(), blob)]).unwrap();
        let child = git.commit_tree(&tree, std::slice::from_ref(&base), "child\n", None, None).unwrap();
        let evidence_ref = format!("refs/wuji/evidence/{base}/approval");
        for refname in ["refs/heads/main", "refs/heads/integration"] {
            let update = RefUpdate { refname: refname.into(), old: None, new: base.clone() };
            assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated, "{name}");
        }
        record_evidence(&git, &log, "approval", &base, "zit@host", "", None).unwrap();
        let evidence_oid = git.read_ref(&evidence_ref).unwrap().unwrap();
        let packed = format!("# pack-refs with: peeled\n{base} refs/heads/main\n{base} refs/heads/integration\n{evidence_oid} {evidence_ref}\n");
        fs.write_whole(&git.common_dir().unwrap().join("packed-refs"), packed.as_bytes()).unwrap();
        if mismatch && delete {
            let update = RefUpdate { refname: "refs/heads/integration".into(), old: Some(base.clone()), new: child.clone() };
            assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated, "{name}");
        }
        let (refname, resolved, packed_oid) = match ref_kind {
            0 => ("refs/heads/main", base.clone(), base.clone()),
            1 => ("refs/heads/integration", if mismatch { child.clone() } else { base.clone() }, base.clone()),
            _ => (evidence_ref.as_str(), evidence_oid.clone(), evidence_oid.clone()),
        };
        let value = if mismatch { &child } else { &packed_oid };
        let input = if delete { format!("{value} {ZERO} {refname}\n") } else { format!("{ZERO} {value} {refname}\n") };
        let hook = GuardHook::ReferenceTransaction { state: "prepared".into() };
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let rule = EvidenceRule { land: vec![], publish: vec!["ccjin-proven".into()] };
        let packs = read_guard_packs(&git, &fs, &hook, &input, &refs, &[]).unwrap();
        assert_eq!(packs, vec![RefFacts { refname: refname.into(), resolved: Some(resolved), packed: Some(packed_oid) }], "{name}");
        let evidence = read_guard_evidence(&git, &hook, &input, &refs).unwrap();
        let got = guard_decide_with_packs(&hook, &input, &refs, &[], None, Some(&rule), None, &evidence, &packs);
        assert!(matches!((&got, mismatch), (GuardVerdict::Allow, false) | (GuardVerdict::Refuse { .. }, true)), "{name}: {got:?}");
    }
}
