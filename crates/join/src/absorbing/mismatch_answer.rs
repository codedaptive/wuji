use super::AbsorbAnswer;
use wuji_types::Oid;
use std::path::PathBuf;

/// None when `expected` (T's tree with every folded hunk applied) is `actual` (the rewritten tip's tree). Otherwise
/// Mismatch naming `differing`, the paths where the two trees differ, in the order given.
pub(crate) fn mismatch_answer(expected: &Oid, actual: &Oid, differing: &[PathBuf]) -> Option<AbsorbAnswer> {
    (expected != actual).then(|| AbsorbAnswer::Mismatch {
        paths: differing.iter().map(|path| path.to_string_lossy().into_owned()).collect(),
    })
}
