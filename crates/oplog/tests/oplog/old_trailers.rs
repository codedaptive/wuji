// codechi:test zut
use git_memory::GitMemory;
use oplog::{ChangeId, ChangeIdError, WujiTrailerError, WujiTrailers};
use wuji_types::GitError;

fn failure() -> GitError {
    GitError { args: vec!["interpret-trailers".into()], code: Some(1), stderr: "failed".into() }
}

#[test]
fn read_wuji_trailers() {
    let git = GitMemory::new("repo");
    for fields in [
        "Mortar-Change-Id: kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk\nMortar-Zone: z\nMortar-Request: r",
        "Wuji-Change-Id: kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk\nMortar-Change-Id: abc\nWuji-Zone: z\nMortar-Zone: old\nWuji-Request: r\nMortar-Request: old",
    ] {
        let actual = oplog::read_wuji_trailers(&git, &format!("subject\n\n{fields}\n")).unwrap();
        assert_eq!(actual.change_id.unwrap().as_str(), "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk");
        assert_eq!(actual.zone.as_deref(), Some("z"));
        assert_eq!(actual.request.as_deref(), Some("r"));
    }
    assert!(matches!(oplog::read_wuji_trailers(&git, "subject\n\nMortar-Change-Id: abc\n"),
        Err(WujiTrailerError::ChangeId(ChangeIdError::Malformed { text, .. })) if text == "abc"));
    git.fail_once("trailers", failure());
    assert!(matches!(oplog::read_wuji_trailers(&git, "subject"), Err(WujiTrailerError::Git(e)) if e == failure()));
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
