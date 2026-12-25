// codechi:test zit
use wuji_api::GitRemote;
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use testkit::raw_git;

#[test]
fn ls_remote() {
    let local = repo();
    let remote = repo();
    let tip = commit(&remote.git, &tree(&remote.git, &[]), &[], "topic");
    let topic = (tip.clone(), "refs/heads/team/topic".to_string());
    let other = (tip.clone(), "refs/heads/team/xtopic".to_string());
    set_ref(&remote.git, &topic.1, &tip);
    set_ref(&remote.git, &other.1, &tip);
    raw_git(&local.path, &["remote", "add", "peer", remote.path.to_str().unwrap()], &raw_opts());
    let missing_path = local.path.join("no-such-remote.git").to_str().unwrap().to_string();
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let refused = format!("http://127.0.0.1:{}/none.git", closed.local_addr().unwrap().port());
    drop(closed);
    crate::rows([
        ("all refs", ("peer", vec![], Ok(vec![topic.clone(), other]))),
        ("whole part", ("peer", vec!["topic".into()], Ok(vec![topic]))),
        ("no match", ("peer", vec!["opic".into()], Ok(vec![]))),
        ("unknown", ("missing", vec![], Err((Some(128), true)))),
        ("missing path", (missing_path.as_str(), vec![], Err((Some(128), true)))),
        ("refused connection", (refused.as_str(), vec![], Err((Some(128), true)))),
    ], |(name, patterns, expected)| {
        assert_eq!(local.git.ls_remote(name, &patterns).map_err(|e| (e.code, e.is_unreachable())), expected);
    });
}
