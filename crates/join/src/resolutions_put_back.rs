//! ResolutionsPutBack: what put_back_resolutions did to the remembered-resolutions store. A declaration only; the
//! integration tests in tests/resolution/put_back.rs read it.

/// The keys of a resolve op's resolution values, by what put_back_resolutions found. A key already holding its
/// before (absent, when its before is none) is back already and is in neither list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResolutionsPutBack {
    /// The keys this call set back to their before, or removed when the store had no entry before; in the op's value
    /// order.
    pub put_back: Vec<String>,
    /// The keys written since the op, holding neither their before nor their after, left as they are; in the op's
    /// value order.
    pub kept: Vec<String>,
}
