// codechi:test zit
use git_memory::GitMemory;
use land::read_guard_packs;
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs, GitRepo};
use wuji_types::{
    guard_decide_with_packs, GuardHook, GuardVerdict, LandRefs, RefFacts, RefMove, RefUpdate, UpdateRefsOutcome,
};

const ZERO: &str = "0000000000000000000000000000000000000000";

#[test]
fn pack_refs_transactions_and_non_pack_moves() {
    for (name, ref_kind, delete, mismatch, intent, allow) in [
        ("origin create", 0, false, false, false, true),
        ("origin delete", 0, true, false, false, true),
        ("integration create", 1, false, false, false, true),
        ("integration delete", 1, true, false, false, true),
        ("evidence create", 2, false, false, false, true),
        ("evidence delete", 2, true, false, false, true),
        ("create does not resolve to new", 0, false, true, false, false),
        ("delete is not packed at old", 1, true, true, false, false),
        ("evidence creation with intent", 3, false, false, true, false),
        ("evidence creation without intent", 3, false, false, false, false),
    ] {
        let git = GitMemory::new("/repo");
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
        let evidence_oid = git.write_blob(b"record\n").unwrap();
        assert_eq!(git.update_refs(&[RefUpdate { refname: evidence_ref.clone(), old: None, new: evidence_oid.clone() }]).unwrap(), UpdateRefsOutcome::Updated, "{name}");
        let packed = format!("# pack-refs with: peeled\n{base} refs/heads/main\n{base} refs/heads/integration\n{evidence_oid} {evidence_ref}\n");
        fs.write_whole(&git.common_dir().unwrap().join("packed-refs"), packed.as_bytes()).unwrap();
        if mismatch && delete {
            let update = RefUpdate { refname: "refs/heads/integration".into(), old: Some(base.clone()), new: child.clone() };
            assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated, "{name}");
        }
        let raw_ref = format!("refs/wuji/evidence/{base}/x");
        let (refname, resolved, packed_oid) = match ref_kind {
            0 => ("refs/heads/main", Some(base.clone()), Some(base.clone())),
            1 => ("refs/heads/integration", Some(if mismatch { child.clone() } else { base.clone() }), Some(base.clone())),
            2 => (evidence_ref.as_str(), Some(evidence_oid.clone()), Some(evidence_oid.clone())),
            _ => (raw_ref.as_str(), None, None),
        };
        let value = if mismatch || ref_kind == 3 { &child } else { packed_oid.as_ref().unwrap() };
        let input = if delete { format!("{value} {ZERO} {refname}\n") } else { format!("{ZERO} {value} {refname}\n") };
        let hook = GuardHook::ReferenceTransaction { state: "prepared".into() };
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let packs = read_guard_packs(&git, &fs, &hook, &input, &refs, &[]).unwrap();
        assert_eq!(packs, vec![RefFacts { refname: refname.into(), resolved, packed: packed_oid }], "{name}");
        let moves = [RefMove { refname: refname.into(), old: None, new: child.clone() }];
        let got = guard_decide_with_packs(&hook, &input, &refs, &[], if intent { Some(&moves) } else { None }, &packs);
        assert!(matches!((&got, allow), (GuardVerdict::Allow, true) | (GuardVerdict::Refuse { .. }, false)), "{name}: {got:?}");
    }
}
