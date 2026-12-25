// codechi:test rit
use wuji_api::{GitObjects, GitRepo};
use crate::fixture::{commit, repo, tree};
use crate::support::raw_opts;
use gitio::Git;
use std::panic::catch_unwind;
use testkit::{raw_git, RawGitOpts};
use wuji_types::Oid;

fn annotated_tag(git: &Git, name: &str, commit: &Oid) -> Oid {
    raw_git(&git.repo(), &["tag", "-a", "-m", "t", name, commit.as_str()], &raw_opts());
    let output = raw_git(&git.repo(), &["rev-parse", name], &raw_opts());
    Oid::parse(String::from_utf8(output.stdout).unwrap().trim_end()).unwrap()
}

fn non_utf8_commit(git: &Git, tree: &Oid) -> Oid {
    let mut object = format!("tree {}\nauthor ", tree.as_str()).into_bytes();
    object.extend_from_slice(b"Author\xff <author@example.com> 1234567890 +0000\ncommitter Committer <committer@example.com> 1234567890 +0000\n\nmessage\xff\n");
    let output = raw_git(&git.repo(), &["hash-object", "-t", "commit", "-w", "--stdin"], &RawGitOpts {
        stdin: Some(object), ..raw_opts()
    });
    Oid::parse(String::from_utf8(output.stdout).unwrap().trim_end()).unwrap()
}

#[test]
fn tree_of_peels_to_the_tree() {
    let mut failed = Vec::new();
    for name in ["non-UTF-8 commit", "annotated tag", "tree id", "blob"] {
        let result = catch_unwind(|| {
            let r = repo();
            let contents = tree(&r.git, &[("file", b"contents\n")]);
            let input = match name {
                "non-UTF-8 commit" => non_utf8_commit(&r.git, &contents),
                "annotated tag" => annotated_tag(&r.git, "tag", &commit(&r.git, &contents, &[], "normal\n")),
                "tree id" => contents.clone(),
                "blob" => r.git.write_blob(b"x\n").unwrap(),
                _ => unreachable!(),
            };
            if name == "blob" {
                assert!(r.git.tree_of(&input).is_err());
                return;
            }
            let expected = if name == "tree id" {
                contents
            } else {
                let output = raw_git(&r.git.repo(), &["rev-parse", &format!("{}^{{tree}}", input.as_str())], &raw_opts());
                Oid::parse(String::from_utf8(output.stdout).unwrap().trim_end()).unwrap()
            };
            assert_eq!(r.git.tree_of(&input), Ok(expected));
            if name == "non-UTF-8 commit" {
                assert!(r.git.commit_info(&input).is_err());
            }
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
