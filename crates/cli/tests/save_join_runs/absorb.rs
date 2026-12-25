// codechi:test rit
use std::{collections::BTreeMap, fs, path::Path, process::{Command, Output, Stdio}};
use gitio::Git;
#[cfg(unix)]
use wuji_api::GitRepo;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::Oid;
use testkit::{raw_git, RawGitOpts, TestRepo};
use crate::{json::{self, Value}, support::{Config, OwnDir, ZoneConfig, CHILD_ENV, write_fixture_config}};

const REQUEST: &str = "refs/heads/req/core/task";

struct AbsorbFixture {
    repo: TestRepo,
    tmp: OwnDir,
    git: Git,
    request: std::path::PathBuf,
    base: Oid,
}

impl AbsorbFixture {
    fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        fs::create_dir_all(repo.path.join("src")).unwrap();
        fs::write(repo.path.join("src/a"), b"base a\n").unwrap();
        fs::write(repo.path.join("src/b"), b"base b\n").unwrap();
        fs::write(repo.path.join("src/c"), b"old one\nold two\n").unwrap();
        raw(&repo.path, &["add", "-A"]);
        raw(&repo.path, &["commit", "-qm", "base"]);
        let git = Git::new(&repo.path);
        let base = git.rev_parse("HEAD").unwrap().unwrap();
        write_fixture_config(&repo.path, &Config {
            origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
            zones: BTreeMap::from([("core".into(), ZoneConfig { paths: vec!["src".into()] })]),
            root_files: vec![], build_dirs: vec![], cap_bytes: wuji_types::DEFAULT_SIZE_CAP,
            floor_bytes: 0, formatter: None,
        }).unwrap();
        let request = repo.path.join("request");
        let fixture = Self { repo, tmp: OwnDir::new(), git, request, base };
        let zone = fixture.repo.path.join("zone");
        let made = fixture.run(&fixture.repo.path, &["--actor", "harness", "folder", "zone", "core", zone.to_str().unwrap()]);
        assert_eq!(made.status.code(), Some(0), "{made:?}");
        let made = fixture.run(&fixture.repo.path, &["--actor", "harness", "folder", "request", "core", "task", fixture.request.to_str().unwrap(), "--paths", "src"]);
        assert_eq!(made.status.code(), Some(0), "{made:?}");
        fixture
    }
    fn command(&self, cwd: &Path, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
        cmd.current_dir(cwd).env_clear().envs(CHILD_ENV)
            .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", &self.repo.path)
            .env("USERPROFILE", &self.repo.path).env("TMPDIR", &self.tmp.0)
            .env("TMP", &self.tmp.0).env("TEMP", &self.tmp.0).env("CODETEAM_SESSION", "harness")
            .args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        cmd
    }
    fn run(&self, cwd: &Path, args: &[&str]) -> Output { self.command(cwd, args).output().unwrap() }
    fn app(&self, args: &[&str]) -> Output { self.run(&self.request, args) }
    fn write(&self, path: &str, bytes: &[u8]) { fs::write(self.request.join(path), bytes).unwrap(); }
    fn head(&self) -> Oid { self.git.read_ref(REQUEST).unwrap().unwrap() }
    fn files(&self) -> Vec<Vec<u8>> { ["src/a", "src/b", "src/c"].iter().map(|p| fs::read(self.request.join(p)).unwrap()).collect() }
    fn save_two(&self) -> (Oid, Oid, String, String) {
        self.write("src/a", b"base a\nadded a\n");
        let first = json::check(self.app(&["--json", "save", "Add a"]), "save", 0, "saved");
        let a = self.head();
        self.write("src/b", b"base b\nadded b\n");
        let second = json::check(self.app(&["--json", "save", "Add b"]), "save", 0, "saved");
        (a, self.head(), first.text("change_id").into(), second.text("change_id").into())
    }
    fn fixes(&self) {
        self.write("src/a", b"base a\nfixed a\n");
        self.write("src/b", b"base b\nfixed b\n");
    }
}

fn raw(path: &Path, args: &[&str]) -> Vec<u8> {
    raw_git(path, args, &RawGitOpts { env: vec![("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()), ("GIT_CONFIG_NOSYSTEM".into(), "1".into())], ..Default::default() }).stdout
}

fn field<'a>(value: &'a Value, name: &str) -> &'a Value {
    let Value::Object(fields) = value else { panic!("expected object: {value:?}") };
    &fields.iter().find(|(key, _)| key == name).unwrap().1
}

#[test]
fn absorb_folds_each_fix_into_its_commit_and_undo_puts_the_index_back() {
    let f = AbsorbFixture::new();
    let (old_first, old_tip, first_id, second_id) = f.save_two();
    f.fixes();
    f.write("src/c", b"old one\nnew unowned\nold two\n");
    let files = f.files();
    let report = json::check(f.app(&["--json", "absorb"]), "absorb", 0, "absorbed");
    let folded = report.items("folded");
    assert_eq!(folded.len(), 2);
    for (path, old) in [("src/a", &old_first), ("src/b", &old_tip)] {
        let fold = folded.iter().find(|v| field(v, "path") == &Value::Text(path.into())).unwrap();
        assert_eq!(field(fold, "commit"), &Value::Text(old.as_str().into()));
    }
    let left = report.items("left");
    assert_eq!(left.len(), 1);
    assert_eq!(field(&left[0], "path"), &Value::Text("src/c".into()));
    assert_eq!(field(&left[0], "start"), &Value::Number(2));
    assert_eq!(field(&left[0], "count"), &Value::Number(1));
    let new_tip = f.head();
    let commits = raw(&f.request, &["rev-list", "--reverse", &format!("{}..{}", f.base, new_tip)]);
    let commits = std::str::from_utf8(&commits).unwrap().lines().map(|s| Oid::parse(s).unwrap()).collect::<Vec<_>>();
    assert_eq!(commits.len(), 2);
    for (commit, expected) in [(&commits[0], first_id), (&commits[1], second_id)] {
        let message = f.git.commit_info(commit).unwrap().message;
        assert_eq!(
            wuji_types::pick_wuji_trailers(&wuji_api::GitObjects::trailers(&f.git, &message).unwrap())
                .unwrap().change_id.unwrap().as_str(),
            expected,
        );
    }
    assert_eq!(raw(&f.request, &["show", &format!("{}:src/a", commits[0])]), b"base a\nfixed a\n");
    assert_eq!(raw(&f.request, &["show", &format!("{}:src/b", commits[1])]), b"base b\nfixed b\n");
    assert_eq!(f.files(), files);
    assert_eq!(raw(&f.request, &["write-tree"]), raw(&f.request, &["rev-parse", "HEAD^{tree}"]));
    assert_eq!(raw(&f.request, &["diff", "--name-only"]), b"src/c\n");
    let undo = f.app(&["undo"]);
    assert_eq!(undo.status.code(), Some(0), "{undo:?}");
    assert_eq!(f.head(), old_tip);
    assert_eq!(raw(&f.request, &["write-tree"]), raw(&f.request, &["rev-parse", "HEAD^{tree}"]));
    assert_eq!(f.files(), files);
}

#[test]
fn absorb_folds_two_hunks_of_one_file_into_their_owners() {
    let f = AbsorbFixture::new();
    f.write("src/c", b"first bad\n1\n2\n3\n4\n5\n6\n7\n8\n9\n10\nold two\n");
    json::check(f.app(&["--json", "save", "First line"]), "save", 0, "saved");
    let first = f.head();
    f.write("src/c", b"first bad\n1\n2\n3\n4\n5\n6\n7\n8\n9\n10\nsecond bad\n");
    json::check(f.app(&["--json", "save", "Second line"]), "save", 0, "saved");
    let second = f.head();
    f.write("src/c", b"first fixed\n1\n2\n3\n4\n5\n6\n7\n8\n9\n10\nsecond fixed\n");
    let report = json::check(f.app(&["--json", "absorb"]), "absorb", 0, "absorbed");
    let folded = report.items("folded");
    assert_eq!(folded.len(), 2);
    for (line, old) in [(1, &first), (12, &second)] {
        let fold = folded.iter().find(|v| field(v, "start") == &Value::Number(line)).unwrap();
        assert_eq!(field(fold, "path"), &Value::Text("src/c".into()));
        assert_eq!(field(fold, "commit"), &Value::Text(old.as_str().into()));
    }
    let new_tip = f.head();
    let commits = raw(&f.request, &["rev-list", "--reverse", &format!("{}..{}", f.base, new_tip)]);
    let commits = std::str::from_utf8(&commits).unwrap().lines().collect::<Vec<_>>();
    assert_eq!(commits.len(), 2);
    assert_eq!(raw(&f.request, &["show", &format!("{}:src/c", commits[0])]), b"first fixed\n1\n2\n3\n4\n5\n6\n7\n8\n9\n10\nold two\n");
    assert_eq!(raw(&f.request, &["show", &format!("{}:src/c", commits[1])]), b"first fixed\n1\n2\n3\n4\n5\n6\n7\n8\n9\n10\nsecond fixed\n");
    assert!(report.strings("left").is_empty());
}

#[cfg(unix)]
#[test]
fn absorb_preserves_executable_mode() {
    use std::os::unix::fs::PermissionsExt;
    let f = AbsorbFixture::new();
    f.write("src/a", b"base a\nadded a\n");
    fs::set_permissions(f.request.join("src/a"), fs::Permissions::from_mode(0o755)).unwrap();
    json::check(f.app(&["--json", "save", "Executable"]), "save", 0, "saved");
    f.write("src/a", b"base a\nfixed a\n");
    let report = json::check(f.app(&["--json", "absorb"]), "absorb", 0, "absorbed");
    assert_eq!(report.items("folded").len(), 1);
    let entry = raw(&f.request, &["ls-tree", f.head().as_str(), "src/a"]);
    assert!(entry.starts_with(b"100755 blob "), "{entry:?}");
    assert_eq!(raw(&f.request, &["show", &format!("{}:src/a", f.head())]), b"base a\nfixed a\n");
}

#[cfg(unix)]
#[test]
fn absorb_propagates_verification_git_failure_without_moving_or_logging() {
    let f = AbsorbFixture::new();
    f.write("src/a", b"base a\nadded a\n");
    json::check(f.app(&["--json", "save", "Add a"]), "save", 0, "saved");
    let tip = f.head();
    f.write("src/a", b"base a\nfixed a\n");
    let common = f.git.common_dir().unwrap();
    let files = oplog_files::Files::at(&common);
    let logged = || oplog::read_valued_log_in(files.store()).unwrap().records.iter().map(|v| v.record.kind.clone()).collect::<Vec<String>>();
    let before = logged().len();
    let shim = f.tmp.0.join("verification-shim");
    fs::create_dir(&shim).unwrap();
    testkit::write_git_path_shim(&shim, br#"
if has_arg merge-tree "$@"; then
  : > "$TMPDIR/absorb-merged"
fi
if [ -f "$TMPDIR/absorb-merged" ] && has_arg commit-tree "$@"; then
  result=$("$real_git" "$@")
  printf '%s\n' "$result" > "$TMPDIR/absorb-rewritten"
  printf '%s\n' "$result"
  exit 0
fi
if [ -f "$TMPDIR/absorb-rewritten" ] && has_arg log "$@" && has_arg "$(cat "$TMPDIR/absorb-rewritten")" "$@"; then
  : > "$TMPDIR/absorb-verification-failed"
  exit 128
fi
exec "$real_git" "$@"
"#).unwrap();
    let mut command = f.command(&f.request, &["--json", "absorb"]);
    command.env("PATH", testkit::path_with_first(&shim));
    let output = command.output().unwrap();
    assert!(f.tmp.0.join("absorb-verification-failed").exists(), "{output:?}");
    let rewritten = fs::read_to_string(f.tmp.0.join("absorb-rewritten")).unwrap();
    let rewritten = Oid::parse(rewritten.trim()).unwrap();
    assert_ne!(rewritten, tip);
    assert_eq!(f.git.commit_info(&rewritten).unwrap().parents, vec![f.base.clone()]);
    assert!(!output.status.success(), "{output:?}");
    assert_eq!(f.head(), tip);
    let added = logged().split_off(before);
    assert!(!added.is_empty() && added.iter().all(|kind| kind == "snapshot"), "{added:?}");
}

#[test]
fn absorb_refuses_an_orphan_attempt_folder() {
    let f = AbsorbFixture::new();
    f.save_two();
    let tries = f.repo.path.join("tries");
    json::check(f.app(&["--json", "--actor", "harness", "folder", "attempts", "1", tries.to_str().unwrap()]), "folder", 0, "made");
    let branch = "refs/heads/try/core/task/1";
    assert!(tries.join("try-1").is_dir());
    assert!(f.git.read_ref(branch).unwrap().is_some());
    raw(&f.repo.path, &["update-ref", "-d", branch]);
    assert!(f.git.read_ref(branch).unwrap().is_none());
    f.fixes();
    let report = json::check(f.app(&["--json", "absorb"]), "absorb", 3, "refused");
    assert!(report.lines().contains("try-1"));
    assert_eq!(report.text("next"), "wait for the harness to keep or drop the attempts");
}

#[cfg(unix)]
#[test]
fn absorb_killed_before_the_index_move_is_finished_by_the_next_absorb() {
    use std::os::unix::process::ExitStatusExt;
    let f = AbsorbFixture::new();
    let (_, old_tip, _, _) = f.save_two();
    f.fixes();
    let files = f.files();
    let shim = f.tmp.0.join("git-shim");
    fs::create_dir(&shim).unwrap();
    testkit::write_git_path_kill_shim(&shim, 2, testkit::KillPoint::After).unwrap();
    let mut command = f.command(&f.request, &["--json", "absorb"]);
    command.env("PATH", testkit::path_with_first(&shim));
    let killed = testkit::run_with_kill_gate(&mut command, &f.tmp.0).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    let tip = f.head();
    assert_ne!(tip, old_tip);
    let status = json::read(f.app(&["--json", "status"]), "status", 0);
    assert_eq!(status.text("outcome"), "stalled");
    assert_eq!(status.text("stalled_from"), old_tip.as_str());
    assert_eq!(status.text("stalled_to"), tip.as_str());
    assert_eq!(status.text("next"), "ccwuji absorb");
    let repeat = f.app(&["absorb"]);
    assert_eq!(repeat.status.code(), Some(0), "{repeat:?}");
    assert_eq!(f.head(), tip);
    assert_eq!(raw(&f.request, &["write-tree"]), raw(&f.request, &["rev-parse", "HEAD^{tree}"]));
    assert_eq!(f.files(), files);
}

#[cfg(unix)]
#[test]
fn absorb_killed_before_the_index_move_is_finished_by_save() {
    use std::os::unix::process::ExitStatusExt;
    let f = AbsorbFixture::new();
    let (_, old_tip, _, _) = f.save_two();
    f.fixes();
    let files = f.files();
    let shim = f.tmp.0.join("git-shim");
    fs::create_dir(&shim).unwrap();
    testkit::write_git_path_kill_shim(&shim, 2, testkit::KillPoint::After).unwrap();
    let mut command = f.command(&f.request, &["--json", "absorb"]);
    command.env("PATH", testkit::path_with_first(&shim));
    let killed = testkit::run_with_kill_gate(&mut command, &f.tmp.0).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    let tip = f.head();
    assert_ne!(tip, old_tip);
    let report = json::check(f.app(&["--json", "save", "Save fixes"]), "save", 0, "unchanged");
    assert_eq!(report.text("finished_move_from"), old_tip.as_str());
    assert_eq!(report.text("finished_move_to"), tip.as_str());
    assert!(!report.flag("written"));
    assert_eq!(f.head(), tip);
    assert_eq!(raw(&f.request, &["write-tree"]), raw(&f.request, &["rev-parse", &format!("{tip}^{{tree}}")]));
    assert_eq!(f.files(), files);
}

#[cfg(unix)]
#[test]
fn absorb_killed_before_the_index_move_leaves_an_index_elsewhere_alone() {
    use std::os::unix::process::ExitStatusExt;
    let f = AbsorbFixture::new();
    let (_, old_tip, _, _) = f.save_two();
    f.fixes();
    let files = f.files();
    let shim = f.tmp.0.join("git-shim");
    fs::create_dir(&shim).unwrap();
    testkit::write_git_path_kill_shim(&shim, 2, testkit::KillPoint::After).unwrap();
    let mut command = f.command(&f.request, &["--json", "absorb"]);
    command.env("PATH", testkit::path_with_first(&shim));
    let killed = testkit::run_with_kill_gate(&mut command, &f.tmp.0).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    let tip = f.head();
    assert_ne!(tip, old_tip);
    raw(&f.request, &["read-tree", f.base.as_str()]);
    let base_tree = raw(&f.request, &["rev-parse", &format!("{}^{{tree}}", f.base)]);
    assert_ne!(base_tree, raw(&f.request, &["rev-parse", &format!("{old_tip}^{{tree}}")]));
    assert_ne!(base_tree, raw(&f.request, &["rev-parse", &format!("{tip}^{{tree}}")]));
    assert_eq!(raw(&f.request, &["write-tree"]), base_tree);
    json::check(f.app(&["--json", "absorb"]), "absorb", 0, "nothing-to-absorb");
    assert_eq!(raw(&f.request, &["write-tree"]), base_tree);
    assert_eq!(f.head(), tip);
    assert_eq!(f.files(), files);
    let status = json::read(f.app(&["--json", "status"]), "status", 0);
    assert!(status.is_null("stalled_from"));
    assert!(status.is_null("stalled_to"));
}
