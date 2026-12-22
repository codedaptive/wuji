//! Dropping a request folder whether or not its branch joined: what remove would lose is kept under
//! `refs/wuji/dropped/<zone>/<request>/<op id>/`, then the folder, its branch and its snapshot ref go in one op
//! (SPEC-folders WO-folders-5 "Drop", WO-folders-8 "The teardown's order", "Set aside").

mod apply_drop;
mod drop_op;
mod drop_request_set_aside;
mod dropped;
mod gone_snapshot_differs;
mod kept_refs;
mod locate_folder;
mod partner_holders;
mod tear_down_dropped;

#[cfg(test)]
mod drop_op_tests;
#[cfg(test)]
mod kept_refs_tests;

pub(crate) use apply_drop::apply_drop;
pub(crate) use drop_op::drop_op;
pub use drop_request_set_aside::drop_request_set_aside;
pub use dropped::Dropped;
pub(crate) use gone_snapshot_differs::gone_snapshot_differs;
pub(crate) use kept_refs::kept_refs;
pub(crate) use locate_folder::locate_folder;
pub(crate) use partner_holders::partner_holders;
pub(crate) use tear_down_dropped::tear_down_dropped;
