// codechi:test zut
use crate::save_trailers::save_trailers;
use wuji_types::SnapshotTarget;
use wuji_types::ChangeId;

#[test]
fn change_id_then_request_then_zone() {
    let target = SnapshotTarget::Request {
        zone: "snapshot".to_string(),
        request: "r3".to_string(),
        attempt: None,
        actor: "agent-a".to_string(),
    };
    let change_id = ChangeId::parse("kkkkllllmmmmnnnnooooppppqqqqrrrr").unwrap();
    assert_eq!(
        save_trailers(Some(&change_id), &target),
        vec![
            ("Wuji-Change-Id".to_string(), "kkkkllllmmmmnnnnooooppppqqqqrrrr".to_string()),
            ("Wuji-Request".to_string(), "r3".to_string()),
            ("Wuji-Zone".to_string(), "snapshot".to_string()),
        ]
    );
}

#[test]
fn checkout_has_no_trailers() {
    let target =
        SnapshotTarget::Checkout { branch: "refs/heads/feature/x".to_string(), actor: "agent-a".to_string() };
    assert_eq!(save_trailers(None, &target), Vec::<(String, String)>::new());
}
