//! SweptRefs: what a ref sweep did and what it left alone.
//! A bare type; tests/folders/sweeps.rs covers it through sweep_refs.

use std::path::PathBuf;

use super::{HeldFolder, UnreachableFolder};

/// sweep_refs' answer: the refnames it deleted; the gone folders it tore down, by their paths as git listed them;
/// the listed folders it could not reach, in the order git lists them, none of which it touched; and the gone,
/// joined folders it left alone because their last snapshot's tree differs from their branch tip's (or gitio
/// refused to read either), each with why.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SweptRefs {
    pub deleted: Vec<String>,
    pub gone: Vec<PathBuf>,
    pub unreachable: Vec<UnreachableFolder>,
    pub held: Vec<HeldFolder>,
}
