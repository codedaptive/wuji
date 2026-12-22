//! Private real-repository fixtures shared by the zone integration tests; caller holds lock and recovers.
use crate::support::{run, setup, Fixture};
use folders::{make_request_folder_waiting, FolderError};
use crate::FOLDERS_WAIT;
use gitio::{Git, Oid};
use oplog::{with_lock, HeldLockError, KillPidProbe, LockName, OpPhase, OpRecord, OpResult, ProtectedRef, RefMove};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
use std::process::Command;
pub const ACTOR: &str = "folders-maintenance-integration-caller";
pub const BRANCH: &str = "refs/heads/req/red/one";
pub const ORIGIN: &str = "refs/heads/trunk";
pub const SNAP: &str = "refs/wuji/snap/red/one";

#[cfg(unix)]
pub struct DenyAccess { path: PathBuf, mode: u32 }
#[cfg(unix)]
impl DenyAccess {
    pub fn new(path: &Path) -> Self {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(path).unwrap().permissions().mode();
        fs::set_permissions(path, fs::Permissions::from_mode(0o0)).unwrap();
        Self { path: path.to_owned(), mode }
    }
}
#[cfg(unix)]
impl Drop for DenyAccess {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&self.path, fs::Permissions::from_mode(self.mode)).unwrap();
    }
}

#[cfg(unix)]
pub fn nested_request(f: &Fixture) -> (PathBuf, PathBuf) {
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let parent = f.repo.path.join("restricted-parent");
    fs::create_dir(&parent).unwrap();
    let folder = parent.join("request");
    make_request_folder_waiting(&setup(&f.git, &folder), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    run(&f.git, &["update-ref", SNAP, f.head.as_str()]);
    (parent, folder)
}

pub struct Removal { pub f: Fixture, pub folder: PathBuf, pub local: Git, pub git_dir: PathBuf }
impl Removal {
    pub fn new() -> Self {
        let f = Fixture::new();
        run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
        let folder = f.repo.path.join("removable");
        make_request_folder_waiting(&setup(&f.git, &folder), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        let local = Git::new(folder.clone());
        let git_dir = f.git.git_dir(&folder).unwrap();
        Self { f, folder, local, git_dir }
    }
    pub fn remove_set_aside(&self) -> Result<folders::Removed, FolderError> {
        removed_finished(caller(&self.f.git, &self.f.common, || {
            folders::remove_set_aside(&self.f.git, &self.folder, true, &[], None, &|_: &Path| false, ORIGIN, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)
        }))
    }
    pub fn snapshot(&self) { run(&self.f.git, &["update-ref", SNAP, self.f.head.as_str()]); }
}
/// Points SNAP at a commit whose tree is the head's `kit` subtree, so the snapshot differs from the branch tip's tree.
#[cfg(unix)]
pub fn differing_snapshot(m: &Removal) {
    let tree = String::from_utf8(run(&m.f.git, &["rev-parse", "HEAD:kit"])).unwrap();
    let commit = String::from_utf8(run(&m.f.git, &["commit-tree", tree.trim(), "-p", m.f.head.as_str(), "-m", "snapshot work"])).unwrap();
    run(&m.f.git, &["update-ref", SNAP, commit.trim()]);
}

/// Writes a commit with non-UTF-8 author and message bytes, using the supplied tree and fixture head as parent.
#[cfg(unix)]
pub fn non_utf8_commit(m: &Removal, tree: &str) -> Oid {
    let mut object = format!("tree {}\nparent {}\nauthor ", tree.trim(), m.f.head).into_bytes();
    object.extend_from_slice(b"Author\xff <author@example.com> 1234567890 +0000\ncommitter Committer <committer@example.com> 1234567890 +0000\n\nmessage\xff\n");
    let output = testkit::raw_git(&m.f.git.repo, &["hash-object", "-t", "commit", "-w", "--stdin"], &testkit::RawGitOpts {
        stdin: Some(object), ..Default::default()
    });
    Oid::parse(String::from_utf8(output.stdout).unwrap().trim()).unwrap()
}

/// A remove_set_aside answer with the folders it set aside deleted on Ok (finish_set_aside must leave none), so the
/// files are gone; an error leaves its set-aside folders for sweep_set_aside.
pub fn removed_finished(answer: Result<(folders::Removed, Vec<folders::SetAside>), FolderError>) -> Result<folders::Removed, FolderError> {
    answer.map(|(removed, aside)| { assert!(folders::finish_set_aside(&aside).is_empty()); removed })
}

pub fn caller<T>(git: &Git, common: &Path, work: impl FnOnce() -> Result<T, FolderError>) -> Result<T, FolderError> {
    match with_lock(git, common, &LockName::Folders, "maintenance-integration", &KillPidProbe, || {
        oplog::recover(git, common).map_err(FolderError::Oplog)?;
        work()
    }) {
        Ok(value) => Ok(value),
        Err(HeldLockError::Work(error)) => Err(error),
        Err(other) => panic!("unexpected caller-lock failure: {other:?}"),
    }
}
pub fn sweep(f: &Fixture, git: &Git, zones: &[String], extra: &[String], protected: &[ProtectedRef]) -> Result<Vec<String>, FolderError> {
    caller(git, &f.common, || folders::sweep_refs(git, ACTOR, zones, extra, protected, &KillPidProbe, FOLDERS_WAIT)).map(|swept| swept.deleted)
}
#[cfg(unix)]
pub fn worktree(git: &Git, branch: &str) -> gitio::Worktree {
    git.worktree_list().unwrap().into_iter().find(|w| w.branch.as_deref() == Some(branch)).unwrap()
}
#[cfg(unix)]
pub fn edit_volume(record: &Path, volume: u64, replacement: Option<u64>) {
    let text = fs::read_to_string(record).unwrap();
    let old = format!(",\"volume\":\"{volume}\"");
    assert!(text.contains(&old));
    let new = replacement.map(|v| format!(",\"volume\":\"{v}\"")).unwrap_or_default();
    fs::write(record, text.replace(&old, &new)).unwrap();
}
pub fn child(f: &Fixture, message: &str) -> Oid {
    let tree = String::from_utf8(run(&f.git, &["rev-parse", "HEAD^{tree}"])).unwrap();
    let bytes = run(&f.git, &["commit-tree", tree.trim_end(), "-p", f.head.as_str(), "-m", message]);
    Oid::parse(std::str::from_utf8(&bytes).unwrap().trim_end()).unwrap()
}
pub fn refs(git: &Git) -> BTreeMap<String, String> {
    String::from_utf8(run(git, &["for-each-ref", "--format=%(refname) %(objectname)"])).unwrap().lines()
        .map(|line| { let (name, id) = line.split_once(' ').unwrap(); (name.into(), id.into()) }).collect()
}
/// The values of each op record from `start` on, in log order.
#[cfg(unix)]
pub fn values_from(f: &Fixture, start: usize) -> Vec<Vec<(String, String)>> {
    oplog::read_valued_log(&f.common).unwrap().records[start..].iter().map(|r| r.values.clone()).collect()
}
/// The teardown values (SPEC-folders WO-folders-8 "The teardown's order", step 1) of one gone folder listed at
/// `listed`, made on `volume`, whose parent is the nearest ancestor that answers.
#[cfg(unix)]
pub fn gone_values(listed: &Path, volume: u64) -> Vec<(String, String)> {
    let ancestor = listed.parent().unwrap().display().to_string();
    [("folder.1", listed.display().to_string()), ("folder.1.presence", "gone".to_string()),
     ("folder.1.record_volume", volume.to_string()), ("folder.1.ancestor", ancestor),
     ("folder.1.ancestor_volume", volume.to_string())]
        .into_iter().map(|(name, value)| (name.to_string(), value)).collect()
}
pub fn log(f: &Fixture) -> Vec<u8> { fs::read(oplog::oplog_path(&f.common)).unwrap() }
pub fn records(f: &Fixture) -> Vec<OpRecord> { oplog::read_op_log(&f.common).unwrap().records }

pub fn assert_delete_pair(records: &[OpRecord], kind: &str, names: &[&str], old: &Oid) {
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].phase, OpPhase::Intent);
    assert_eq!(records[0].result, None);
    assert_eq!(records[1].phase, OpPhase::Done);
    assert_eq!(records[1].result, Some(OpResult::Moved));
    assert!(!records[0].op_id.is_empty());
    assert_eq!(records[0].op_id, records[1].op_id);
    let wanted = names.iter().map(|name| RefMove { refname: (*name).into(), old: Some(old.clone()), new: Oid::parse(&"0".repeat(40)).unwrap() }).collect::<Vec<_>>();
    for record in records {
        assert_eq!(record.kind, kind);
        assert_eq!(record.actor, ACTOR);
        assert_eq!(record.moves, wanted);
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Observed { refs: BTreeMap<String, String>, index: Vec<u8>, files: Vec<(PathBuf, Option<Vec<u8>>)>, record: Option<Vec<u8>>, pub log: Vec<u8> }
pub fn observe(m: &Removal) -> Observed {
    let mut files = Vec::new(); walk(&m.folder, &m.folder, &mut files); files.sort();
    Observed { refs: refs(&m.f.git), index: run(&m.local, &["ls-files", "--stage", "-z"]), files,
        record: fs::read(m.git_dir.join("wuji-folder.json")).ok(), log: log(&m.f) }
}
fn walk(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, Option<Vec<u8>>)>) {
    for item in fs::read_dir(dir).unwrap() {
        let item = item.unwrap(); let path = item.path(); let relative = path.strip_prefix(root).unwrap().into();
        if item.file_type().unwrap().is_dir() { out.push((relative, None)); walk(root, &path, out); }
        else { out.push((relative, Some(fs::read(path).unwrap()))); }
    }
}

/// Observe real maintenance from a test child: `entry` runs with a `git` shim first on its PATH; the optional boundary
/// action happens at worktree removal or at the CAS. Returns the child, the after-remove marker and the
/// verbs log (one line per git call: its verb, empty when it has none); the child's env carries the repository and
/// common dir (read back by `worker_git`).
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
pub fn instrument(f: &Fixture, action: &str, name: &str, new: &Oid, entry: &str) -> (Command, PathBuf, PathBuf) {
    use crate::support::shim_child;
    let marker = f.common.join(format!("maintenance-{action}.after-remove"));
    let verbs = f.common.join(format!("maintenance-{action}.verbs"));
    let mut child = shim_child(entry, &f.common.join(format!("maintenance-{action}")), br#"verb=$(git_word 1 "$@")
printf '%s\n' "$verb" >> "$WUJI_TEST_VERBS"
if [ "$WUJI_TEST_ACTION" = git-error ] && [ -f "$WUJI_TEST_AFTER_REMOVE" ] && [ "$verb" = update-ref ] && has_arg --stdin "$@"; then
  printf 'fixture common-dir error\n' >&2; exit 67
fi
if [ "$WUJI_TEST_ACTION" = sweep-race ] && [ "$verb" = update-ref ] && has_arg --stdin "$@" && [ ! -f "$WUJI_TEST_AFTER_REMOVE" ]; then
  "$real_git" -C "$WUJI_TEST_REPO" update-ref "$WUJI_TEST_REF" "$WUJI_TEST_NEW"
  printf 'raced\n' > "$WUJI_TEST_AFTER_REMOVE"
fi
if [ "$WUJI_TEST_ACTION" = delete-on-snapshot-read ] && [ "$verb" = show-ref ] && has_arg "$WUJI_TEST_SNAP" "$@"; then
  "$real_git" -C "$WUJI_TEST_REPO" update-ref -d "$WUJI_TEST_REF" "$WUJI_TEST_NEW"
  printf 'deleted\n' > "$WUJI_TEST_AFTER_REMOVE"
fi
if [ "$verb" = worktree ] && [ "$(git_word 2 "$@")" = remove ]; then
  if [ "$WUJI_TEST_ACTION" = refuse-readonly ]; then
    chmod 555 "$WUJI_TEST_ADMIN" || exit 1
    printf 'fixture worktree removal refused\n' >&2; exit 128
  fi
  "$real_git" "$@"
  printf 'removed\n' > "$WUJI_TEST_AFTER_REMOVE"
  case "$WUJI_TEST_ACTION" in
    move-ref) "$real_git" -C "$WUJI_TEST_REPO" update-ref "$WUJI_TEST_REF" "$WUJI_TEST_NEW";;
    oplog-error) printf 'not-json\n' >> "$WUJI_TEST_OPLOG";;
  esac
  exit 0
fi
exec "$real_git" "$@"
"#);
    child.env("WUJI_TEST_ACTION", action).env("WUJI_TEST_REF", name).env("WUJI_TEST_NEW", new.as_str())
        .env("WUJI_TEST_OPLOG", oplog::oplog_path(&f.common)).env("WUJI_TEST_AFTER_REMOVE", &marker)
        .env("WUJI_TEST_VERBS", &verbs).env("WUJI_TEST_REPO", &f.repo.path).env("WUJI_TEST_COMMON", &f.common);
    (child, marker, verbs)
}

/// In an `instrument` child: the value its parent set for `name`.
// Unix only: a git shim script (an exec bit); its only callers are gated with it.
#[cfg(unix)]
pub fn given(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} unset: this runs only as instrument's child"))
}
/// In an `instrument` child: the fixture's repository, through the shim on PATH, and its common dir.
// Unix only: a git shim script (an exec bit); its only callers are gated with it.
#[cfg(unix)]
pub fn worker_git() -> (Git, PathBuf) { (Git::new(given("WUJI_TEST_REPO")), given("WUJI_TEST_COMMON").into()) }
