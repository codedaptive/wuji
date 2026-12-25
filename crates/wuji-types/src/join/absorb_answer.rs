use crate::{Fold, Left};
use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AbsorbAnswer {
    Absorbed { from: Oid, to: Oid, folded: Vec<Fold>, left: Vec<Left> },
    NothingToFold { left: Vec<Left> },
    OwnMerge { commit: Oid },
    Mismatch { paths: Vec<String> },
}
