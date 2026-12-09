//! The words of `ccwuji squash`, read: the zone, the caller's message and the part of the zone, if any.
//! A declaration only; parse_squash_args_tests.rs covers it through the SquashArgs that parse_squash_args returns.

use land::SquashPart;

/// The zone the config names; the --message text, kept as given; the --fix or --without part, None for the whole
/// zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SquashArgs {
    pub zone: String,
    pub message: Option<String>,
    pub part: Option<SquashPart>,
}
