//! SweptRefs: what a ref sweep did and what it left alone.
//! A bare type; tests/folders/sweeps.rs covers it through sweep_refs_named.

use super::UnreachableFolder;

/// sweep_refs_named's answer: the refnames it deleted, and the listed folders it could not reach, in the order git
/// lists them, none of which it touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweptRefs {
    pub deleted: Vec<String>,
    pub unreachable: Vec<UnreachableFolder>,
}
