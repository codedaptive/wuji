// codechi:test zut
use super::BranchPush;
use crate::Oid;

const ONE: &str = "1111111111111111111111111111111111111111";
const TWO: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn branch_push_remote_ahead_carries_the_remote_id() {
    let ahead = BranchPush::RemoteAhead { remote_id: oid(ONE) };
    assert_ne!(ahead, BranchPush::RemoteAhead { remote_id: oid(TWO) });
    let BranchPush::RemoteAhead { remote_id } = ahead else { panic!("another variant") };
    assert_eq!(remote_id.as_str(), "1111111111111111111111111111111111111111");
}

#[test]
fn branch_push_remote_ahead_differs_from_diverged_with_the_same_id() {
    let diverged = BranchPush::Diverged { remote_id: Some(oid(ONE)), missing_here: false };
    assert_ne!(BranchPush::RemoteAhead { remote_id: oid(ONE) }, diverged);
}

#[test]
fn branch_push_pushed_carries_id_and_kept() {
    let pushed = BranchPush::Pushed { id: oid(ONE), kept: Some("refs/wuji-kept/a".to_string()) };
    assert_ne!(pushed, BranchPush::Pushed { id: oid(ONE), kept: None });
    let BranchPush::Pushed { id, kept } = pushed else { panic!("another variant") };
    assert_eq!(id.as_str(), "1111111111111111111111111111111111111111");
    assert_eq!(kept.as_deref(), Some("refs/wuji-kept/a"));
}
