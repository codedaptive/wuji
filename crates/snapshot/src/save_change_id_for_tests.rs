// codechi:test zut
use crate::save_change_id_for::save_change_id_for;
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::io::ErrorKind;
use wuji_types::{ChangeId, ChangeIdError, GitError, Oid, SnapshotError, SnapshotTarget};

#[test]
fn save_change_id_for_reuses_or_draws_for_a_request_and_answers_none_for_a_checkout() {
    let head = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let request = SnapshotTarget::Request {
        zone: "snapshot".to_string(),
        request: "r3".to_string(),
        attempt: None,
        actor: "agent-a".to_string(),
    };
    let checkout =
        SnapshotTarget::Checkout { branch: "refs/heads/feature/x".to_string(), actor: "agent-a".to_string() };
    let ours = "work\n\nWuji-Change-Id: kkkkllllmmmmnnnnooooppppqqqqrrrr\nWuji-Request: r3\nWuji-Zone: snapshot\n";
    let id = |text: &str| ChangeId::parse(text).unwrap();
    let rows = [
        ("checkout reads no trailers and draws no id", &checkout, ours, true, Ok(None)),
        ("request reuses its id", &request, ours, false, Ok(Some(id("kkkkllllmmmmnnnnooooppppqqqqrrrr")))),
        ("request draws an id", &request, "work\n", false, Ok(Some(id("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzy")))),
        (
            "request without its id",
            &request,
            "work\n\nWuji-Request: r3\nWuji-Zone: snapshot\n",
            false,
            Err(head.clone()),
        ),
    ];
    for (case, target, message, calls_fail, expected) in rows {
        let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
        let log = LogMemory::new(&git);
        if calls_fail {
            git.fail_once("trailers", GitError::refusal(vec![], "trailers must not be read"));
            log.fail_change_id_once(ChangeIdError::Random { source: ErrorKind::Other.into() });
        }
        let found = save_change_id_for(&git, &log, target, &head, message).map_err(|error| match error {
            SnapshotError::ChangeIdMissing { head } => head,
            other => panic!("{case}: {other:?}"),
        });
        assert_eq!(found, expected, "{case}");
    }
}
