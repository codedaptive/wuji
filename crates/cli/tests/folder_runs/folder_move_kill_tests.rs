use std::{fs, os::unix::process::ExitStatusExt};
use testkit::{path_with_first, raw_git, run_with_kill_gate, test_child, write_git_path_shim, RawGitOpts};
use crate::support::GIT_WORDS;
use super::keep_fixture::{Fixture, REQUEST, ops, text};
use wuji_api::GitRefs;

const KILL_AFTER_REAL_MOVE: &[u8] = br#"worker=$PPID
if [ "$(git_word 1 "$@")" = read-tree ] && has_arg -m "$@" && has_arg -u "$@" \
  && ! has_arg -n "$@" && ! has_arg --no-sparse-checkout "$@"; then
  "$real_git" "$@" || exit $?
  printf 'armed\n' > "$TESTKIT_GATE_ARMED"
  kill -KILL "$worker"
  IFS= read -r release < "$TESTKIT_GATE_RELEASE"
  [ "$release" = release ] || exit 97
  if kill -0 "$worker" 2>/dev/null; then printf 'not-reaped\n' > "$TESTKIT_GATE_ACK"; else printf 'reaped\n' > "$TESTKIT_GATE_ACK"; fi
  exit 0
fi
exec "$real_git" "$@"
"#;

#[test]
fn a_keep_killed_after_its_folder_read_tree_is_already_done_on_a_plain_repeat() {
    use wuji_types::{
        OpPhase::{Done, Intent},
        OpResult::Moved,
    };

    let fx = Fixture::new();
    let before = ops(&fx.common).len();
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.request_tip.clone()));
    assert_ne!(fx.request_tip, fx.tips[1]);
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"a\n");
    let shimbin = fx.repo.path.join("shimbin");
    fs::create_dir(&shimbin).unwrap();
    write_git_path_shim(&shimbin, &[GIT_WORDS, KILL_AFTER_REAL_MOVE].concat()).unwrap();
    let mut worker = test_child("keep_fixture::keep_worker").unwrap();
    worker.env("WUJI_TEST_ROOT", &fx.repo.path).env("WUJI_TEST_TMP", &fx.tmp.0)
        .env("WUJI_TEST_REQUEST", &fx.request).env("WUJI_TEST_PATH", path_with_first(&shimbin));
    let killed = run_with_kill_gate(&mut worker, &fx.repo.path).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.tips[1].clone()));
    let index = raw_git(&fx.request, &["write-tree"], &RawGitOpts::default()).stdout;
    let tree = raw_git(&fx.request, &["rev-parse", &format!("{}^{{tree}}", fx.tips[1])], &RawGitOpts::default()).stdout;
    assert_eq!(index, tree);
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"two\n");
    let killed_ops = ops(&fx.common);
    let logged = &killed_ops[before..];
    assert_eq!(logged.iter().map(|r| (r.kind.as_str(), r.phase, r.result.clone())).collect::<Vec<_>>(),
        [("folder-keep", Intent, None), ("folder-keep", Done, Some(Moved))]);
    assert_eq!(logged[0].op_id, logged[1].op_id);

    let repeated = fx.keep(2);
    let out = text(&repeated);
    crate::json::check(repeated, "folder", 0, "already-done");
    fx.assert_kept_two(&out);
    let index = raw_git(&fx.request, &["write-tree"], &RawGitOpts::default()).stdout;
    let tree = raw_git(&fx.request, &["rev-parse", &format!("{}^{{tree}}", fx.tips[1])], &RawGitOpts::default()).stdout;
    assert_eq!(index, tree);
    let repeated_ops = ops(&fx.common);
    let logged = &repeated_ops[killed_ops.len()..];
    assert_eq!(logged.iter().map(|r| (r.kind.as_str(), r.phase)).collect::<Vec<_>>(), [
        ("lock-takeover", Intent), ("lock-takeover", Done), ("snapshot", Intent),
        ("snapshot", Done), ("lock-takeover", Intent), ("lock-takeover", Done),
    ]);
    assert!(logged[0].reason.contains("join-core"));
    assert!(logged[4].reason.contains("folder-request-folder"));
    let observe = || (
        raw_git(&fx.repo.path, &["for-each-ref", "--format=%(refname) %(objectname)"], &RawGitOpts::default()).stdout,
        raw_git(&fx.request, &["ls-files", "--stage"], &RawGitOpts::default()).stdout,
        fs::read(oplog_files::oplog_path(&fx.common)).unwrap(),
        fs::read(fx.request.join("src/a/a.txt")).unwrap(),
    );
    let state = observe();
    crate::json::check(fx.keep(2), "folder", 0, "already-done");
    assert_eq!(observe(), state);
}
