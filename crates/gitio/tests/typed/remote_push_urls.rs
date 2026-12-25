// codechi:test zit
use wuji_api::GitRemote;
use crate::fixture::repo;
use crate::support::raw_opts;
use testkit::raw_git;

#[test]
fn remote_push_urls() {
    let local = repo();
    let remote = repo();
    let url = remote.path.to_str().unwrap();
    raw_git(&local.path, &["remote", "add", "peer", url], &raw_opts());
    raw_git(&local.path, &["remote", "add", "publish", url], &raw_opts());
    raw_git(&local.path, &["config", "--local", "remote.publish.pushurl", "elsewhere"], &raw_opts());
    crate::rows([
        ("url", ("peer", Ok(vec![url.to_owned()]))),
        ("pushurl", ("publish", Ok(vec!["elsewhere".to_string()]))),
        ("unknown", ("missing", Err(Some(2)))),
    ], |(name, expected)| {
        assert_eq!(local.git.remote_push_urls(name).map_err(|e| e.code), expected);
    });
}
