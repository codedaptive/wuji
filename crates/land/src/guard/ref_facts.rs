//! RefFacts: what the caller read for one ref a reference-transaction input names. A bare type;
//! guard_decide_with_packs_tests exercises it.

use gitio::Oid;

/// `resolved`: the ref's value now (gitio read_ref), None when it does not resolve. `packed`: the value packed-refs
/// holds for it, None when the file is absent, cannot be read, or has no line for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefFacts {
    pub refname: String,
    pub resolved: Option<Oid>,
    pub packed: Option<Oid>,
}
