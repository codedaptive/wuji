//! squash_part: part of a zone squashed onto origin (a fix folded into the squash that is out, or the zone less the
//! requests held back), with the commits taken put first on the zone in one op when they are not.

mod check_squash_out;
mod decide_order;
mod read_fix_held;
mod read_zone_commits;
mod record_squash_part;
mod reorder;
mod reorder_zone;
mod squash_in_place;
// The module is named after the type it holds, which shares the folder's name.
#[allow(clippy::module_inception)]
mod squash_part;
mod squash_part_answer;
mod squash_part_error;
mod squash_part_error_display;
mod squash_part_error_from_hooked;
mod squash_part_error_from_read;
mod squash_part_error_from_squash;
mod squash_part_error_source;
mod squash_part_op;
mod squash_part_refs_joined;
mod squash_part_with_commit_hooks_settling;
mod squash_reordered;
mod taken_commits;
mod zone_commit;
mod zone_order;

// Its table's row type is a tuple of five columns, spelled out where the rows are written.
#[cfg(test)]
#[allow(clippy::type_complexity)]
mod decide_order_tests;
#[cfg(test)]
mod squash_part_error_display_tests;
#[cfg(test)]
mod squash_part_error_from_read_tests;
#[cfg(test)]
mod squash_part_error_source_tests;
#[cfg(test)]
mod squash_part_op_tests;
#[cfg(test)]
mod squash_part_refs_joined_tests;
#[cfg(test)]
mod taken_commits_tests;

pub use squash_part::SquashPart;
pub use squash_part_answer::SquashPartAnswer;
pub use squash_part_error::SquashPartError;
pub use squash_part_refs_joined::squash_part_refs_joined;
pub use squash_part_with_commit_hooks_settling::squash_part_with_commit_hooks_settling;

pub(crate) use check_squash_out::check_squash_out;
pub(crate) use decide_order::decide_order;
pub(crate) use read_fix_held::read_fix_held;
pub(crate) use read_zone_commits::read_zone_commits;
pub(crate) use record_squash_part::record_squash_part;
pub(crate) use reorder::Reorder;
pub(crate) use reorder_zone::reorder_zone;
pub(crate) use squash_in_place::squash_in_place;
pub(crate) use squash_part_error_from_read::squash_part_error_from_read;
pub(crate) use squash_part_op::squash_part_op;
pub(crate) use squash_reordered::squash_reordered;
pub(crate) use taken_commits::taken_commits;
pub(crate) use zone_commit::ZoneCommit;
pub(crate) use zone_order::ZoneOrder;
