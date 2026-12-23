// codechi:test zit
use super::*;
use std::io::{Error, ErrorKind};
use system_memory::Method;
use wuji_api::FileSystem;
use wuji_types::GitError;

#[test]
fn resolve_reports_the_unwritable_join_state_path() {
    let r = Paused::new("none"); r.first();
    r.f.write(&r.path, b"resolved\n");
    let before = r.f.state(); let text = r.state_text();
    r.f.files.fail_once(Method::WriteWhole, Error::from(ErrorKind::PermissionDenied));
    let result = r.resolve(&r.caller_tree());
    assert!(matches!(&result, Err(JoinRunError::StateWrite { path, .. }) if *path == r.state_path()), "{result:?}");
    r.f.assert_state(&before); assert_eq!(r.state_text(), text);
}

#[test]
fn real_state_encoding_and_decoding_round_trip_escaped_unicode_and_control_paths_through_resolve() {
    let controls: String = (1u32..0x20).map(|c| char::from_u32(c).unwrap()).collect();
    let unix_rows = if cfg!(unix) { vec!["a\"b\\c\nd\te\rf\u{8}g\u{c}h".to_string(), controls] } else { Vec::new() };
    for name in unix_rows.into_iter().chain(["café/日本.txt".into(), "x,y]z".into()]) {
        let r = Paused::named(&name, "none");
        assert!(r.state_text().contains("\"files_written\":false"));
        r.first();
        r.f.write(&name, b"resolved\n");
        let to = rebased(r.resolve(&r.caller_tree()).unwrap(), &r.tip);
        let info = r.f.git.commit_info(&to).unwrap();
        assert_eq!(r.f.blob(&info.tree, &name), b"resolved\n");
        assert_one_rebase(&r, &to);
    }
}

#[test]
fn delete_modify_conflict_with_absent_version_is_skipped_then_deleted_without_reverting_unrelated_zone_work() {
    let f = Fixture::new();
    let base_tree = f.tree(&[("original", b"original payload\n"), ("outside", b"old outside\n")]);
    let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
    let zone_tree = f.tree(&[("outside", b"advanced zone work\n")]);
    let zone = f.commit(&zone_tree, std::slice::from_ref(&base), "zone deletes original\n", &author("Zone", "1700000100 +0000"));
    let request_tree = f.tree(&[("original", b"edited payload\n"), ("outside", b"old outside\n")]);
    let tip = f.commit(&request_tree, std::slice::from_ref(&base), "request edits original\n", &author("Topic", "1700000200 +0000"));
    join_refs(&f, &zone, &tip);
    let r = Paused { f, path: "original".into(), base, bad: tip.clone(), tip, zone, extras: vec![] };
    let answer = r.f.join(REQUEST_REF, ACTOR).unwrap();
    assert!(matches!(answer, JoinAnswer::Conflicted { files, .. } if files == vec![PathBuf::from("original")]));
    let caller_tree = r.f.tree(&[("outside", b"stale caller outside\n")]);
    let first = r.resolve(&caller_tree).unwrap();
    assert!(matches!(first, JoinAnswer::FilesWritten { files, skipped, gitlinks, .. }
        if files.is_empty() && skipped == vec![PathBuf::from("original")] && gitlinks.is_empty()));
    assert_eq!(r.f.read("original").unwrap(), b"edited payload\n", "nothing is written for a path the conflicted tree lacks");
    r.f.files.remove_file(&r.f.top.join("original")).unwrap();
    let to = rebased(r.resolve(&caller_tree).unwrap(), &r.tip);
    assert_eq!(r.f.git.commit_info(&to).unwrap().tree, r.f.tree(&[("outside", b"advanced zone work\n")]));
    assert_one_rebase(&r, &to);
}

#[test]
fn a_non_gitlink_git_error_is_not_swallowed_by_first_write_classification() {
    let r = Paused::new("none");
    let tree = r.caller_tree(); let before = r.f.state(); let text = r.state_text();
    r.f.git.fail_once("tree_entry_typed", GitError { args: vec![], code: Some(67), stderr: "fixture tree read failed\n".into() });
    let result = r.resolve(&tree);
    assert!(matches!(&result, Err(JoinRunError::Git(error))
        if error.code == Some(67) && error.stderr.contains("fixture tree read failed")), "{result:?}");
    r.f.assert_state(&before); assert_eq!(r.state_text(), text); assert!(r.log().is_empty());
}
