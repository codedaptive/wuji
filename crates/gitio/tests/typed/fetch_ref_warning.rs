// codechi:test zit
use crate::fixture::{commit, repo, set_ref, tree};
use gitio::Git;
use std::{fs, path::PathBuf};
use testkit::{path_with_first, raw_git, test_child, write_git_path_shim};
use wuji_api::GitRemote;
use wuji_types::FetchRefOutcome;

#[test]
fn fetch_ref_warning() {
    let local = repo();
    let remote = repo();
    let tip = commit(&remote.git, &tree(&remote.git, &[]), &[], "topic");
    set_ref(&remote.git, "refs/heads/topic", &tip);
    raw_git(&local.path, &["remote", "add", "peer", remote.path.to_str().unwrap()], &crate::support::raw_opts());
    let shim = local.path.join(".git/shim");
    fs::create_dir(&shim).unwrap();
    let warning = "warning: fetch_ref_warning shim";
    let marker = shim.join("fetched");
    let script = format!("if has_arg fetch \"$@\"; then echo '{warning}' >&2; : > \"$MARKER\"; fi\nexec \"$real_git\" \"$@\"\n");
    write_git_path_shim(&shim, script.as_bytes()).unwrap();
    let output = test_child("fetch_ref_warning::worker").unwrap()
        .env("PATH", path_with_first(&shim))
        .env("REPO", &local.path)
        .env("WARNING", warning)
        .env("MARKER", &marker)
        .output().unwrap();
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("test result: ok. 1 passed; 0 failed;"),
        "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(marker.exists(), "shim never ran a fetch");
}

#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let repo = PathBuf::from(std::env::var_os("REPO").unwrap());
    let warning = std::env::var("WARNING").unwrap();
    match Git::new(&repo).fetch_ref("peer", "refs/heads/no-such", "refs/remotes/peer/no-such") {
        Ok(outcome) => assert_eq!(outcome, FetchRefOutcome::MissingSource),
        Err(e) => {
            assert!(e.stderr.contains(&warning), "shim warning missing: code={:?}, stderr={}", e.code, e.stderr);
            panic!("expected MissingSource: code={:?}, stderr={}", e.code, e.stderr);
        }
    }
}
