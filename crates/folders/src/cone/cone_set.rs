//! What widen_waiting or narrow_waiting answers: the folder's cone after the call, and whether the call changed it.
//! A bare type; tests/folders/widen_narrow.rs exercises it.

/// `paths` is the folder's sparse list as gitio's sparse_list reads it after the call, each path converted to a
/// String lossily (a byte sequence that is not UTF-8 becomes U+FFFD). `changed` is true when the call ran git to
/// change the cone, false when the cone already held what was asked and nothing ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConeSet {
    pub paths: Vec<String>,
    pub changed: bool,
}
