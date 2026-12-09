//! Judging: how publish_with_gate judges a remote found away from expected (SPEC-land 04, step 1). A bare type;
//! publish_judging passes it, exercised by tests/publish_zit (catch_up.rs with and without `catch_up`, the other
//! publish files without).

/// On: a remote found away from expected is judged (judge_remote): one that contains expected is taken in
/// (OriginMoved); one behind or diverged stands (the gate's Stood), and with `catch_up` one behind is caught up by a
/// push leased at what it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Judging {
    On { catch_up: bool },
}
