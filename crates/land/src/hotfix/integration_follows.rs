//! integration_follows: whether a hotfix moves integration with the local origin (SPEC-land 11, "Step 2").
//! integration_follows_tests covers it.

use gitio::Oid;

/// True only when no landing is in flight (`landing` false: no landing state) and `integration` stands at `origin`,
/// the local origin before the move. A landing in flight keeps integration and its state as they are.
pub(crate) fn integration_follows(landing: bool, integration: &Oid, origin: &Oid) -> bool {
    !landing && integration == origin
}
