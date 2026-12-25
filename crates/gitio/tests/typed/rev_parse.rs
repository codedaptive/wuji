// codechi:test zit
use wuji_api::GitRefs;
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use testkit::{raw_git, RawGitOpts};
use wuji_types::Oid;

#[test]
fn rev_parse() {
    let r = repo();
    let output = raw_git(&r.path, &["hash-object", "-w", "--stdin"], &RawGitOpts {
        stdin: Some(b"blob\n".to_vec()), ..raw_opts()
    });
    let blob = Oid::parse(String::from_utf8(output.stdout).unwrap().trim_end()).unwrap();
    let tree = tree(&r.git, &[("file", b"blob\n")]);
    let tip = commit(&r.git, &tree, &[], "tip");
    set_ref(&r.git, "refs/heads/main", &tip);
    set_ref(&r.git, "refs/tags/blob", &blob);
    raw_git(&r.path, &["tag", "-a", "commit-tag", "-m", "tag", tip.as_str()], &raw_opts());
    crate::rows([
        ("blob id", (blob.as_str(), None)),
        ("tree id", (tree.as_str(), None)),
        ("blob ref", ("refs/tags/blob", None)),
        ("HEAD", ("HEAD", Some(&tip))),
        ("commit id", (tip.as_str(), Some(&tip))),
        ("annotated tag", ("refs/tags/commit-tag", Some(&tip))),
    ], |(rev, expected)| {
        assert_eq!(r.git.rev_parse(rev).unwrap().as_ref(), expected);
    });
}
