//! ReleaseAnswer: what release_partners_settling did. A declaration only; tests/partner_base/release.rs exercises each
//! variant.

use crate::RequestBase;
use gitio::Oid;
use std::path::PathBuf;

/// The outcome of a release that was not refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseAnswer {
    /// The request ref moved from `from` to its own commits replayed onto the zone commit its partner merge was made
    /// on; `base` is that commit with no partners. The zone did not move.
    Released { from: Oid, to: Oid, base: RequestBase },
    /// The base has no partners; nothing was read or moved.
    NotOnPartners,
    /// Replaying the request's own commits conflicted in `files`; no ref moved, no state was written and nothing was
    /// logged, so the request keeps its partners.
    Conflicted { files: Vec<PathBuf> },
}
