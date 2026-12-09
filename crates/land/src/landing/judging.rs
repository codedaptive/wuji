//! Judging: whether publish_with_gate judges a remote found away from expected (SPEC-land 04, step 1). A bare type;
//! publish_with_push_checked passes Off and publish_with_push_judged On, exercised by tests/publish_zit (catch_up.rs
//! for On, the other publish files for Off).

/// Off: a remote elsewhere is taken in (OriginMoved) and an absent one is RemoteMissing. On: such a remote is judged
/// (judge_remote): one that contains expected is taken in; one behind or diverged stands (the gate's Stood), and with
/// `catch_up` one behind is caught up by a push leased at what it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Judging {
    Off,
    On { catch_up: bool },
}
