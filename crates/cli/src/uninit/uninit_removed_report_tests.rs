// codechi:test rit
use wuji_types::SetAsideLeft;
use super::{uninit_removed_report, UninitRemoval};
use verbs::report::{ExitCode, OutValue};

#[test]
fn uninit_removed_report_cases() {
    let remote = "the remote origin keeps what Wuji pushed: list it with git ls-remote origin 'refs/wuji/*' 'refs/wuji-backup/*' and delete each with git push origin --delete <ref>";
    let machine = "the machine keeps what is not this repository's: the folder ccvcslib-git-slots-<user id> in the system's temporary folder, and ~/.local/state/ccwuji";
    let config = "git set extensions.worktreeConfig for Wuji's sparse folders; it stays, since Wuji cannot tell whether it was set before: git config --unset extensions.worktreeConfig removes it";
    let empty = UninitRemoval { hooks: vec![], folders: vec![], branches: vec![], refs: vec![], guard_line: None, set_aside_left: vec![], worktree_config: false, remote: Some("origin".into()) };
    let no_remote = UninitRemoval { remote: None, ..empty.clone() };
    let populated = UninitRemoval {
        hooks: vec!["pre-push".into(), "applypatch-msg".into()], folders: vec!["/z".into(), "/a".into()],
        branches: vec!["zone/z".into(), "req/z/r".into()], refs: vec!["refs/wuji/z".into(), "refs/wuji/a".into()],
        guard_line: Some("guard line".into()), set_aside_left: vec![SetAsideLeft { path: "/aside".into(), why: "denied".into() }], worktree_config: true, remote: Some("origin".into()),
    };
    let rows = [
        (empty, vec!["removed the guard's 0 hooks, 0 folders, 0 branches and 0 hidden refs, and Wuji's state", remote, machine], vec![vec![], vec![], vec![], vec![]]),
        (no_remote, vec!["removed the guard's 0 hooks, 0 folders, 0 branches and 0 hidden refs, and Wuji's state", machine], vec![vec![], vec![], vec![], vec![]]),
        (populated, vec!["removed the guard's 2 hooks, 2 folders, 2 branches and 2 hidden refs, and Wuji's state", "guard line", "left files set aside at /aside: denied; delete it yourself", config, remote, machine], vec![vec!["applypatch-msg", "pre-push"], vec!["/a", "/z"], vec!["req/z/r", "zone/z"], vec!["refs/wuji/a", "refs/wuji/z"]]),
    ];
    for (removal, lines, lists) in rows {
        let report = uninit_removed_report(&removal);
        assert_eq!(report.verb, "uninit");
        assert_eq!(report.exit, ExitCode::Done);
        assert_eq!(report.outcome, "removed");
        assert_eq!(report.owner, None);
        assert_eq!(report.lines, lines);
        assert_eq!(report.next, "to take ccwuji off this machine as well, remove it the way you installed it");
        assert_eq!(report.fields, vec![
            ("removed".into(), OutValue::Object(["hooks", "folders", "branches", "refs"].into_iter().zip(lists).map(|(name, list)| (name.into(), OutValue::Texts(list.into_iter().map(str::to_string).collect()))).collect())),
            ("left".into(), OutValue::Texts(lines[1..].iter().map(|s| (*s).into()).collect())),
        ]);
    }
}
