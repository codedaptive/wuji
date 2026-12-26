// codechi:test zut
use git_memory::GitMemory;
use std::path::Path;
use std::sync::Arc;
use wuji_api::{FileSystem, GitObjects, GitRepo};
use wuji_types::{Oid, TreeEntryKind};

fn top() -> &'static str {
    if cfg!(windows) { r"C:\git-memory\repo" } else { "/git-memory/repo" }
}

fn fresh() -> (GitMemory, ()) {
    (GitMemory::new(top()), ())
}

fn fresh_with_files() -> (GitMemory, Arc<system_memory::Memory>) {
    let files = Arc::new(system_memory::Memory::new());
    let git = GitMemory::new(top()).with_files(files.clone());
    files.create_dir_all(git.repo()).unwrap();
    (git, files)
}

fn fresh_bare() -> (GitMemory, Arc<system_memory::Memory>) {
    let files = Arc::new(system_memory::Memory::new());
    let git = GitMemory::new(top()).with_files(files.clone());
    files.create_dir_all(git.repo()).unwrap();
    git.make_bare();
    (git, files)
}

fn pair() -> (GitMemory, GitMemory, String, ()) {
    let local = GitMemory::new(top());
    let remote = GitMemory::new(format!("{}-remote", top()));
    local.add_remote("origin", &remote);
    (local, remote, "origin".into(), ())
}

fn writable() -> (GitMemory, Arc<system_memory::Memory>, impl Fn(&str, &[u8])) {
    let files = Arc::new(system_memory::Memory::new());
    let git = GitMemory::new(top()).with_files(files.clone());
    let root = git.repo().to_owned();
    let keep = files.clone();
    (git, keep, move |path, bytes| {
        files.write_whole(&root.join(path), bytes).unwrap();
    })
}

#[cfg(unix)]
fn link_folder(files: &Arc<system_memory::Memory>, target: &Path, link: &Path) {
    files.make_link(target, link);
}

fn gone_folder(files: &Arc<system_memory::Memory>, path: &Path) {
    files.remove_tree(path).unwrap();
}

fn unmerge(g: &GitMemory, folder: &Path, path: &str) {
    g.mark_unmerged(folder, &[path]).unwrap();
}

fn ignore(g: &GitMemory, folder: &Path, path: &str) {
    g.mark_ignored(folder, path).unwrap();
}

fn typed_tree(g: &GitMemory, entries: &[(&str, TreeEntryKind, &[u8])]) -> Oid {
    let entries: Vec<_> = entries
        .iter()
        .map(|(path, kind, bytes)| {
            let id = match kind {
                TreeEntryKind::NestedRepository => Oid::parse(std::str::from_utf8(bytes).unwrap()).unwrap(),
                _ => g.write_blob(bytes).unwrap(),
            };
            (path.to_string(), *kind, id)
        })
        .collect();
    g.tree_of_entries(&entries).unwrap()
}

#[cfg(unix)]
fn place(files: &Arc<system_memory::Memory>, path: &Path, kind: TreeEntryKind, bytes: &[u8]) {
    use std::os::unix::ffi::OsStrExt;

    files.create_dir_all(path.parent().unwrap()).unwrap();
    match kind {
        TreeEntryKind::File => files.write_whole(path, bytes).unwrap(),
        TreeEntryKind::ExecutableFile => files.write_whole_executable(path, bytes).unwrap(),
        TreeEntryKind::Link => files.make_link(Path::new(std::ffi::OsStr::from_bytes(bytes)), path),
        TreeEntryKind::Folder | TreeEntryKind::NestedRepository => panic!("cannot place {kind:?}"),
    }
}

#[cfg(unix)]
fn runnable(files: &Arc<system_memory::Memory>, path: &Path) -> bool {
    files.runnable(path)
}

#[cfg(unix)]
fn link_target(files: &Arc<system_memory::Memory>, path: &Path) -> Option<Vec<u8>> {
    use std::os::unix::ffi::OsStrExt;
    use wuji_types::FsEntryKind;

    let facts = files.entry(path).unwrap().filter(|facts| facts.kind == FsEntryKind::Link)?;
    Some(facts.target.unwrap().as_os_str().as_bytes().to_vec())
}

fn pin(g: &GitMemory, folder: &Path, path: &str, commit: &Oid) {
    g.plant_nested_pin(folder, path, commit).unwrap();
}

#[cfg(unix)]
fn refuse_commit(g: &GitMemory, hook: &'static str, code: i32, output: &str) {
    g.refuse_commit(wuji_types::HookedCommitRefusal { hook, code, output: output.into() });
}

wuji_api::contract_cases!(folder, writable, gone_folder, link_folder, unmerge, ignore, typed_tree, place, runnable, link_target, pin, refuse_commit);
wuji_api::contract_cases!(remote, pair);
wuji_api::contract_cases!(remote_named, pair);
wuji_api::contract_cases!(repo, fresh_with_files);
wuji_api::contract_cases!(repo_bare, fresh_bare);
wuji_api::contract_cases!(refs, fresh);
wuji_api::contract_cases!(objects, fresh, typed_tree);
wuji_api::contract_cases!(history, fresh, typed_tree);
