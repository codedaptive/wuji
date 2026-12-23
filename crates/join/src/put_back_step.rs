use wuji_types::Oid;

/// The one step for a key, chosen by decide_put_back from the key's pair and what its store entry holds now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PutBackStep {
    /// The entry holds the pair's after: write this blob, the pair's before, over it.
    SetTo(Oid),
    /// The entry holds the pair's after and the store had no entry before: remove it.
    Remove,
    /// The entry already holds the pair's before (or is absent and before is none): nothing to do.
    Back,
    /// The entry holds neither before nor after: it was written since, so it is left as it is.
    Kept,
}
