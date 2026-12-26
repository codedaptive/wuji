use super::{raw, set_identity, write, OwnDir};
use gitio::Git;
use testkit::{raw_git, RawGitOpts};
use wuji_api::{GitRefs, GitRepo};
use wuji_types::Oid;

pub(super) fn main_repo() -> (OwnDir, Git, Oid) {
    let owned = OwnDir::new(); let main = owned.0.join("main");
    raw_git(&owned.0, &["init", "-q", "--initial-branch=main", main.to_str().unwrap()], &RawGitOpts::default());
    set_identity(&main);
    let git = Git::new(main);
    write(git.repo(), "root.txt", b"root\n"); write(git.repo(), "src/file", b"base\n"); write(git.repo(), "sub/keep", b"keep\n");
    raw(&git, &["add", "-A"]); raw(&git, &["commit", "-qm", "base"]);
    raw(&git, &["checkout", "-q", "--detach"]);
    let base = git.rev_parse("HEAD").unwrap().unwrap();
    (owned, git, base)
}
