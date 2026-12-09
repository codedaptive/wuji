//! Widening and narrowing a request or zone folder's cone for one run: widen adds paths without recording them,
//! narrow sets a request folder's cone back to what its record asks, a zone folder's to the caller's paths
//! (SPEC-folders WO-folders-9). Each waits for a held folders lock: widen and narrow the default bound,
//! widen_waiting and narrow_waiting the caller's.

mod cone_set;
mod narrow;
mod narrow_waiting;
mod narrow_cone;
mod same_cone;
mod sparse_listed;
mod unlisted_cone;
mod widen;
mod widen_waiting;

#[cfg(test)]
mod narrow_cone_tests;
#[cfg(test)]
mod same_cone_tests;
#[cfg(test)]
mod unlisted_cone_tests;

pub use cone_set::ConeSet;
pub use narrow::narrow;
pub use narrow_waiting::narrow_waiting;
pub(crate) use narrow_cone::narrow_cone;
pub(crate) use same_cone::same_cone;
pub(crate) use sparse_listed::sparse_listed;
pub(crate) use unlisted_cone::unlisted_cone;
pub use widen::widen;
pub use widen_waiting::widen_waiting;
