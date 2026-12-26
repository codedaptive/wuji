// codechi:test zit
use wuji_api::GitRepo;
use gitio::Git;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Output;
use std::sync::Once;
use testkit::{raw_git, raw_git_output, RawGitOpts, TestRepo};
use wuji_types::{Oid, TreeEntryKind};

fn isolate_git_config() {
    static ENV: Once = Once::new();
    ENV.call_once(|| {
        std::env::set_var("GIT_CONFIG_GLOBAL", "/dev/null");
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    });
}

fn fresh() -> (Git, TestRepo) {
    isolate_git_config();
    let repo = TestRepo::new().unwrap();
    (Git::new(&repo.path), repo)
}

fn fresh_bare() -> (Git, TestRepo) {
    isolate_git_config();
    let repo = TestRepo::new_bare().unwrap();
    (Git::new(&repo.path), repo)
}

fn pair() -> (Git, Git, String, (TestRepo, TestRepo)) {
    let (local, first) = fresh();
    let (remote, second) = fresh();
    (local, remote, second.path.to_str().unwrap().to_owned(), (first, second))
}

fn named_pair() -> (Git, Git, String, (TestRepo, TestRepo)) {
    let (local, remote, path, repos) = pair();
    assert!(git(&repos.0.path, &["remote", "add", "origin", &path]).status.success());
    (local, remote, "origin".to_owned(), repos)
}

fn writable() -> (Git, TestRepo, impl Fn(&str, &[u8])) {
    let (git, repo) = fresh();
    let top = repo.path.clone();
    (git, repo, move |path, bytes| {
        let file = top.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, bytes).unwrap();
    })
}

#[cfg(unix)]
fn link_folder(_: &TestRepo, target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

fn gone_folder(_: &TestRepo, path: &Path) {
    fs::remove_dir_all(path).unwrap();
}

fn git_id(folder: &Path, args: &[&str], stdin: Vec<u8>) -> Oid {
    let output = raw_git(folder, args, &RawGitOpts { stdin: Some(stdin), ..RawGitOpts::default() });
    Oid::parse(String::from_utf8(output.stdout).unwrap().trim()).unwrap()
}

fn typed_tree(g: &Git, entries: &[(&str, TreeEntryKind, &[u8])]) -> Oid {
    let mut lines = String::new();
    let mut folders = std::collections::BTreeMap::<&str, Vec<(&str, TreeEntryKind, &[u8])>>::new();
    for (path, kind, bytes) in entries {
        if let Some((folder, rest)) = path.split_once('/') {
            folders.entry(folder).or_default().push((rest, *kind, bytes));
            continue;
        }
        let mode = match kind {
            TreeEntryKind::File => "100644",
            TreeEntryKind::ExecutableFile => "100755",
            TreeEntryKind::Link => "120000",
            TreeEntryKind::NestedRepository => {
                lines.push_str(&format!("160000 commit {}\t{path}\n", std::str::from_utf8(bytes).unwrap()));
                continue;
            }
            TreeEntryKind::Folder => panic!("{path}: {kind:?} holds no blob"),
        };
        let blob = git_id(&g.repo(), &["hash-object", "-w", "--stdin"], bytes.to_vec());
        lines.push_str(&format!("{mode} blob {}\t{path}\n", blob.as_str()));
    }
    for (folder, entries) in folders {
        let tree = typed_tree(g, &entries);
        lines.push_str(&format!("040000 tree {}\t{folder}\n", tree.as_str()));
    }
    git_id(&g.repo(), &["mktree"], lines.into_bytes())
}

wuji_api::contract_cases!(repo, fresh);
wuji_api::contract_cases!(repo_bare, fresh_bare);
wuji_api::contract_cases!(refs, fresh);
wuji_api::contract_cases!(objects, fresh, typed_tree);
wuji_api::contract_cases!(history, fresh, typed_tree);
wuji_api::contract_cases!(remote, pair);
wuji_api::contract_cases!(remote_named, named_pair);

fn git(folder: &Path, args: &[&str]) -> Output {
    raw_git_output(folder, args, &RawGitOpts::default())
}

fn commit_path(folder: &Path, path: &str, text: &str) {
    fs::write(folder.join(path), text).unwrap();
    assert!(git(folder, &["add", "--", path]).status.success());
    assert!(git(folder, &["commit", "-q", "-m", text.trim_end()]).status.success());
}

fn unmerge(_: &Git, folder: &Path, path: &str) {
    assert!(git(folder, &["checkout", "-q", "-b", "held-topic"]).status.success());
    commit_path(folder, path, "topic\n");
    assert!(git(folder, &["checkout", "-q", "main"]).status.success());
    commit_path(folder, path, "main\n");
    assert!(!git(folder, &["rebase", "--onto", "main", "main~1", "held-topic"]).status.success());
}

fn ignore(g: &Git, folder: &Path, path: &str) {
    let info = g.git_dir(folder).unwrap().join("info");
    fs::create_dir_all(&info).unwrap();
    let mut exclude = fs::OpenOptions::new().create(true).append(true).open(info.join("exclude")).unwrap();
    writeln!(exclude, "/{path}").unwrap();
}

#[cfg(unix)]
fn place(_: &TestRepo, path: &Path, kind: TreeEntryKind, bytes: &[u8]) {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::PermissionsExt;

    fs::create_dir_all(path.parent().unwrap()).unwrap();
    match kind {
        TreeEntryKind::File => fs::write(path, bytes).unwrap(),
        TreeEntryKind::ExecutableFile => {
            fs::write(path, bytes).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        TreeEntryKind::Link => std::os::unix::fs::symlink(std::ffi::OsStr::from_bytes(bytes), path).unwrap(),
        TreeEntryKind::Folder | TreeEntryKind::NestedRepository => panic!("cannot place {kind:?}"),
    }
}

#[cfg(unix)]
fn runnable(_: &TestRepo, path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).unwrap().permissions().mode() & 0o111 != 0
}

#[cfg(unix)]
fn link_target(_: &TestRepo, path: &Path) -> Option<Vec<u8>> {
    use std::os::unix::ffi::OsStrExt;

    let is_link = fs::symlink_metadata(path).is_ok_and(|facts| facts.is_symlink());
    is_link.then(|| fs::read_link(path).unwrap().as_os_str().as_bytes().to_vec())
}

fn pin(_: &Git, folder: &Path, path: &str, commit: &Oid) {
    raw_git(
        folder,
        &["update-index", "--add", "--cacheinfo", "160000", commit.as_str(), path],
        &RawGitOpts::default(),
    );
}

#[cfg(unix)]
fn refuse_commit(g: &Git, hook: &'static str, code: i32, output: &str) {
    use std::os::unix::fs::PermissionsExt;

    let hooks = g.git_dir(g.repo()).unwrap().join("hooks");
    fs::create_dir_all(&hooks).unwrap();
    let file = hooks.join(hook);
    fs::write(&file, format!("#!/bin/sh\nprintf '%s' '{output}'\nexit {code}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
}

wuji_api::contract_cases!(folder, writable, gone_folder, link_folder, unmerge, ignore, typed_tree, place, runnable, link_target, pin, refuse_commit);
