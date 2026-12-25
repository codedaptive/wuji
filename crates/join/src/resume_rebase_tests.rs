// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::{commit, tree};
use crate::state_codec::decode_join_state::decode_join_state;
use crate::state_codec::encode_join_state::encode_join_state;
use crate::join_state::JoinState;
use wuji_types::{JoinAnswer, Partner, PartnerMerge, OpBase, RequestBase, ResolvedBase, JoinRunError, OpPhase, Receipts};
use crate::{make_partner_merge_settling, resolve_on_base_settling};
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::io::{Error, ErrorKind};
use std::path::Path;
use system_memory::{Memory, Method};
use wuji_api::{FileSystem, GitObjects, GitRefs, LogOps};

#[test]
fn resolve_resuming_a_pre_merge_rebased_to_finishes_on_the_rebuilt_merge() {
    for case in ["op and removal", "removal fails"] {
        let git = GitMemory::new("/repo");
        let root = commit(&git, &[], "root", &[("shared", "base")]);
        let zone = commit(&git, &[&root], "zone", &[("shared", "base"), ("zone", "zone")]);
        let p1 = commit(&git, &[&root], "p1", &[("shared", "partner")]);
        let partner = Partner { zone: "p1".into(), request: None, tip: p1 };
        let PartnerMerge::Merged(merge) = make_partner_merge_settling(
            &git, &zone, std::slice::from_ref(&partner), &Receipts(&|_| false),
        ).unwrap().answer else { panic!("{case}: partner merge conflicted") };
        assert_eq!(merge.partners, vec![partner], "{case}");

        let request = commit(
            &git, &[&merge.base], "request", &[("shared", "request"), ("zone", "zone"), ("own", "own")],
        );
        let request_ref = "refs/heads/request/r1";
        set_ref(&git, request_ref, &request);
        let pre = commit(&git, &[&zone], "pre", &[("shared", "base"), ("zone", "zone"), ("own", "own")]);
        let folder_tree = tree(&git, &[("shared", "base"), ("zone", "zone"), ("own", "own")]);
        let state = JoinState {
            request_ref: request_ref.into(),
            request_tip: request.clone(),
            onto: zone.clone(),
            replayed_tip: zone.clone(),
            commit: request.clone(),
            tree: folder_tree.clone(),
            remaining: vec![],
            files: vec!["shared".into()],
            all_files: vec!["shared".into()],
            files_written: true,
            rebased_to: Some(pre.clone()),
            folder_tree: Some(folder_tree.clone()),
            base: Some(RequestBase { base: zone, partners: vec![] }),
            base_before: Some(merge.clone()),
            resolutions: vec![],
        };
        let fs = Memory::new();
        let path = Path::new("/repo/.git/wuji-join.json");
        fs.create_dir_all(path.parent().unwrap()).unwrap();
        fs.write_whole(path, encode_join_state(&state).unwrap().as_bytes()).unwrap();
        let log = LogMemory::new(&git);
        let resolve = || resolve_on_base_settling(
            &git, &log, &fs, Path::new("/repo"), &folder_tree, "actor", &Receipts(&|_| false),
        );
        if case == "removal fails" {
            fs.fail_once(Method::RemoveFile, Error::from(ErrorKind::PermissionDenied));
            let first = resolve();
            assert!(matches!(first, Err(JoinRunError::StateRemove { .. })), "{case}: {first:?}");
            let new = git.read_ref(request_ref).unwrap().expect(case);
            assert_ne!(new, pre, "{case}");
            assert_eq!(git.commit_info(&new).unwrap().parents, vec![merge.base.clone()], "{case}");
            let saved = String::from_utf8(fs.read(path).unwrap().expect(case)).unwrap();
            assert_eq!(decode_join_state(&saved).unwrap().rebased_to, Some(new), "{case}");
        }
        let moved = git.read_ref(request_ref).unwrap();
        let answer = resolve().unwrap().answer;
        let JoinAnswer::Rebased { from, to, .. } = answer.0 else { panic!("{case}: expected rebase") };
        assert_eq!(from, request, "{case}");
        assert_ne!(to, pre, "{case}");
        assert_eq!(answer.1, Some(ResolvedBase { base: merge.clone(), left_partners: vec![] }), "{case}");
        let info = git.commit_info(&to).unwrap();
        assert_eq!(info.parents, vec![merge.base.clone()], "{case}");
        assert_eq!(info.tree, tree(&git, &[("shared", "partner"), ("zone", "zone"), ("own", "own")]), "{case}");
        if case == "removal fails" {
            assert_eq!(moved, Some(to.clone()), "{case}");
        }
        assert_eq!(git.read_ref(request_ref).unwrap(), Some(to), "{case}");
        assert_eq!(fs.read(path).unwrap(), None, "{case}");
        let done: Vec<_> = log.read_valued_log().unwrap().records.into_iter()
            .filter(|op| op.record.kind == "join-rebase" && op.record.phase == OpPhase::Done).collect();
        assert_eq!(done.len(), 1, "{case}");
        let recorded = OpBase::Recorded { before: merge.clone(), after: merge };
        assert_eq!(wuji_types::recorded_base(&done[0]), recorded, "{case}");
    }
}
