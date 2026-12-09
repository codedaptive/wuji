//! Receipts: the caller's matcher for receipt paths, the conflicted paths every merge settles to the onto side. A
//! declaration only; settle_in_tests exercises it.

use std::path::Path;

/// Answers whether a path is a receipt path. The caller builds it from its own patterns; join never sees patterns.
/// A matcher that matches nothing (`Receipts(&|_: &Path| false)`) settles nothing, so every merge is as without it.
pub struct Receipts<'a>(pub &'a dyn Fn(&Path) -> bool);
