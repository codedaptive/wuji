// codechi:test zit
use std::{fs, os::unix::process::{CommandExt, ExitStatusExt}, path::{Path, PathBuf}, process::{Command, Stdio}};
use testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_shim};
use crate::support::{raw, with_store, GIT_WORDS};
use super::uninit::{initialized, run};
use wuji_api::GitRepo;

const KILL_AFTER_WORKTREE_REMOVE: &[u8] = br#"worker=$PPID
if [ "$(git_word 1 "$@")" = worktree ] && [ "$(git_word 2 "$@")" = remove ]; then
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
#[ignore = "worker execs ccwuji under the kill gate"]
fn uninit_worker() {
    let mut ccwuji = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    ccwuji.current_dir(std::env::var_os("WUJI_TEST_REPO").unwrap())
        .env_clear().envs(crate::support::CHILD_ENV)
        .env("PATH", std::env::var_os("WUJI_TEST_PATH").unwrap())
        .env("HOME", std::env::var_os("WUJI_TEST_ROOT").unwrap())
        .env("USERPROFILE", std::env::var_os("WUJI_TEST_ROOT").unwrap())
        .env("TMPDIR", std::env::var_os("WUJI_TEST_TMP").unwrap())
        .env("TMP", std::env::var_os("WUJI_TEST_TMP").unwrap())
        .env("TEMP", std::env::var_os("WUJI_TEST_TMP").unwrap())
        .env("CODETEAM_SESSION", "harness")
        .args(["--json", "--actor", "test", "uninit"])
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for name in ["TESTKIT_GATE_RELEASE", "TESTKIT_GATE_ACK", "TESTKIT_GATE_ARMED"] {
        ccwuji.env(name, std::env::var_os(name).unwrap());
    }
    crate::support::pass_testkit_real_git(&mut ccwuji);
    panic!("exec ccwuji: {}", ccwuji.exec());
}

fn siblings(folder: &Path) -> Vec<PathBuf> {
    let prefix = format!(".{}.wuji-set-aside.", folder.file_name().unwrap().to_string_lossy());
    fs::read_dir(folder.parent().unwrap()).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().unwrap().to_string_lossy().starts_with(&prefix)).collect()
}

#[test]
fn an_uninit_stopped_after_a_worktree_remove_is_finished_by_a_plain_repeat() {
    use wuji_types::OpPhase::{Done, Intent};

    let f = initialized();
    let main = raw(&f.git, &["rev-parse", "refs/heads/main"]);
    let integration = raw(&f.git, &["rev-parse", "refs/heads/integration"]);
    assert!(f.request.exists());
    assert!(f.zone.exists());
    let before = with_store(&f.common, |store| oplog::read_op_log_in(store).unwrap().records.len());
    let shimbin = f.root.join("shimbin");
    fs::create_dir(&shimbin).unwrap();
    write_git_path_shim(&shimbin, &[GIT_WORDS, KILL_AFTER_WORKTREE_REMOVE].concat()).unwrap();
    let shim_path = path_with_first(&shimbin);
    let mut paths = std::env::split_paths(&shim_path);
    let path = std::env::join_paths(std::iter::once(paths.next().unwrap())
        .chain(std::iter::once(Path::new(env!("CARGO_BIN_EXE_ccwuji")).parent().unwrap().to_path_buf()))
        .chain(paths)).unwrap();
    let mut worker = test_child("uninit_kill::uninit_worker").unwrap();
    worker.env("WUJI_TEST_ROOT", &f.root).env("WUJI_TEST_TMP", &f.tmp.0)
        .env("WUJI_TEST_REPO", f.git.repo()).env("WUJI_TEST_PATH", path);
    let killed = run_with_kill_gate(&mut worker, &f.root).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    let records = with_store(&f.common, |store| oplog::read_op_log_in(store).unwrap().records);
    let added = &records[before..];
    let intents: Vec<_> = added.iter().filter(|r| r.kind == "folder-remove" && r.phase == Intent).collect();
    assert_eq!(intents.len(), 1, "{added:?}");
    assert!(intents[0].moves.is_empty(), "{:?}", intents[0]);
    let op_id = &intents[0].op_id;
    assert!(!added.iter().any(|r| r.op_id == *op_id && r.phase == Done));
    assert!(with_store(&f.common, |store| oplog::open_intent_in(store, op_id).unwrap()).is_some());

    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    assert!(!f.common.join("wuji").exists(), "{}", String::from_utf8_lossy(&Command::new("find").arg(f.common.join("wuji")).output().unwrap().stdout));
    assert!(!oplog_files::oplog_path(&f.common).exists());
    assert!(!f.request.exists());
    assert!(!f.zone.exists());
    let worktrees = String::from_utf8(raw(&f.git, &["worktree", "list", "--porcelain"])).unwrap();
    assert!(!worktrees.contains(f.request.to_str().unwrap()));
    assert!(!worktrees.contains(f.zone.to_str().unwrap()));
    assert_eq!(raw(&f.git, &["rev-parse", "refs/heads/main"]), main);
    assert_eq!(raw(&f.git, &["rev-parse", "refs/heads/integration"]), integration);
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname)", "refs/heads/req/", "refs/heads/zone/", "refs/heads/try/", "refs/wuji/"]), b"");
    assert!(siblings(&f.request).is_empty());
    assert!(siblings(&f.zone).is_empty());
}
