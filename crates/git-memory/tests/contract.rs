// codechi:test zut
use git_memory::GitMemory;
use std::path::Path;
use std::sync::Arc;
use wuji_api::{FileSystem, GitRepo};

fn top() -> &'static str {
    if cfg!(windows) { r"C:\git-memory\repo" } else { "/git-memory/repo" }
}

fn fresh() -> (GitMemory, ()) {
    (GitMemory::new(top()), ())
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

wuji_api::contract_cases!(folder, writable, gone_folder, link_folder);
wuji_api::contract_cases!(remote, pair);
wuji_api::contract_cases!(repo, fresh);
wuji_api::contract_cases!(refs, fresh);
wuji_api::contract_cases!(objects, fresh);
wuji_api::contract_cases!(history, fresh);
