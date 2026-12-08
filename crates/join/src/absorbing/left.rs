//! Left: a hunk or a whole path absorb left in the folder. A declaration only; the absorb ZITs in
//! crates/join/tests/absorb/ exercise it.

/// A hunk of `path` that stayed in the folder, named as Fold names one, with `why` it stayed. `start` and `count`
/// are None for a path left whole (a new, deleted or non-text file, or one whose kind changed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Left {
    pub path: String,
    pub start: Option<usize>,
    pub count: Option<usize>,
    pub why: String,
}
