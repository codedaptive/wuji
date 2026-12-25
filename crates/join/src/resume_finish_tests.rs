// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::{commit, tree};
use crate::state_codec::encode_join_state::encode_join_state;
use crate::join_state::JoinState;
use crate::resume_finish::resume_finish;
use wuji_types::{JoinAnswer, Partner, PartnerMerge, RequestBase, ResolvedBase, JoinRunError, Oid, Receipts};
use crate::make_partner_merge_settling;
use git_memory::GitMemory;
use std::io::{Error, ErrorKind};
use std::path::Path;
use system_memory::{Memory, Method};
use wuji_api::{FileSystem, GitRefs};

const REQUEST_REF: &str = "refs/heads/request/r1";
const STATE_PATH: &str = "/repo/.git/wuji-join.json";

struct Paused {
    git: GitMemory,
    fs: Memory,
    zone: Oid,
    merge: RequestBase,
    from: Oid,
    to: Oid,
    folder_tree: Oid,
    state: JoinState,
}

fn paused(to_on_merge: bool) -> Paused {
    let git = GitMemory::new("/repo");
    let root = commit(&git, &[], "root", &[("shared", "base")]);
    let zone = commit(&git, &[&root], "zone", &[("shared", "base"), ("zone", "zone")]);
    let p1 = commit(&git, &[&root], "p1", &[("shared", "partner")]);
    let partner = Partner { zone: "p1".into(), request: None, tip: p1.clone() };
    let PartnerMerge::Merged(merge) =
        make_partner_merge_settling(&git, &zone, std::slice::from_ref(&partner), &Receipts(&|_| false)).unwrap().answer
    else { panic!("partner merge conflicted") };
    assert_eq!(merge.partners, vec![partner]);

    let from = commit(&git, &[&merge.base], "request", &[("shared", "request"), ("zone", "zone"), ("own", "own")]);
    let (parent, shared) = if to_on_merge { (&merge.base, "partner") } else { (&zone, "base") };
    let to = commit(&git, &[parent], "to", &[("shared", shared), ("zone", "zone"), ("own", "own")]);
    set_ref(&git, "refs/heads/zone/join", &zone);
    set_ref(&git, "refs/heads/zone/p1", &p1);
    set_ref(&git, REQUEST_REF, &to);
    let folder_tree = tree(&git, &[("shared", "resolved"), ("zone", "zone"), ("own", "own")]);
    let state = JoinState {
        request_ref: REQUEST_REF.into(),
        request_tip: from.clone(),
        onto: zone.clone(),
        replayed_tip: zone.clone(),
        commit: from.clone(),
        tree: folder_tree.clone(),
        remaining: vec![],
        files: vec!["shared".into()],
        all_files: vec!["shared".into()],
        files_written: true,
        rebased_to: Some(to.clone()),
        folder_tree: Some(folder_tree.clone()),
        base: Some(RequestBase { base: zone.clone(), partners: vec![] }),
        base_before: Some(merge.clone()),
        resolutions: vec![],
    };
    let fs = Memory::new();
    let path = Path::new(STATE_PATH);
    fs.create_dir_all(path.parent().unwrap()).unwrap();
    fs.write_whole(path, encode_join_state(&state).unwrap().as_bytes()).unwrap();
    Paused { git, fs, zone, merge, from, to, folder_tree, state }
}

#[test]
fn resume_finish_answers_the_saved_tip_and_the_base_it_stands_on() {
    for (case, to_on_merge) in [("tip on the merge", true), ("tip off the merge", false)] {
        let Paused { git, fs, zone, merge, from, to, folder_tree, state } = paused(to_on_merge);
        let refs = git.list_refs("refs/").unwrap();
        assert_eq!(refs.len(), 3, "{case}");
        let path = Path::new(STATE_PATH);
        let answer = resume_finish(
            &git, &fs, path, state, from.clone(), to.clone(), Some(folder_tree.clone()), &Receipts(&|_| false),
        ).unwrap().answer;
        let base = if to_on_merge { merge } else { RequestBase { base: zone, partners: vec![] } };
        let rebased = JoinAnswer::Rebased {
            request_ref: REQUEST_REF.into(), from, to: to.clone(), folder_tree: Some(folder_tree),
            not_replayed: vec![],
        };
        assert_eq!(answer, (rebased, Some(ResolvedBase { base, left_partners: vec![] })), "{case}");
        assert_eq!(fs.read(path).unwrap(), None, "{case}");
        assert_eq!(git.read_ref(REQUEST_REF).unwrap(), Some(to), "{case}");
        assert_eq!(git.list_refs("refs/").unwrap(), refs, "{case}");
    }
}

#[test]
fn resume_finish_answers_a_failed_state_removal_as_its_error() {
    let Paused { git, fs, from, to, folder_tree, state, .. } = paused(true);
    fs.fail_once(Method::RemoveFile, Error::from(ErrorKind::PermissionDenied));
    let result = resume_finish(
        &git, &fs, Path::new(STATE_PATH), state, from, to, Some(folder_tree), &Receipts(&|_| false),
    );
    assert!(matches!(result, Err(JoinRunError::StateRemove { .. })), "{result:?}");
}
