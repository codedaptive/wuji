// codechi:test zut
use git_memory::GitMemory;
use wuji_types::{ChangeId, GitError, WujiTrailers};

fn failure() -> GitError {
    GitError { args: vec!["interpret-trailers".into()], code: Some(1), stderr: "failed".into() }
}

#[test]
fn write_wuji_trailers() {
    let git = GitMemory::new("repo");
    let fields = WujiTrailers {
        change_id: Some(ChangeId::parse("kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk").unwrap()),
        zone: Some("z".into()), request: Some("r".into()),
    };
    assert_eq!(oplog::write_wuji_trailers(&git, "subject", &fields).unwrap(),
        "subject\n\nWuji-Change-Id: kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk\nWuji-Request: r\nWuji-Zone: z\n");
    git.fail_once("with_trailers", failure());
    assert_eq!(oplog::write_wuji_trailers(&git, "subject", &fields), Err(failure()));
}
