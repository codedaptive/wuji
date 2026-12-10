//! split_pauses: zone moves and their pauses as two lists. split_pauses_tests covers it.

use crate::after_publish::{ZoneMove, ZoneReplayPause};
use join::Settled;

/// Each ZoneMove with its settled list, in the order given, and beside them each pause present, in the same order.
pub(crate) fn split_pauses(
    moves: Vec<Settled<(ZoneMove, Option<ZoneReplayPause>)>>,
) -> (Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>) {
    let (moves, pauses): (Vec<_>, Vec<_>) = moves
        .into_iter()
        .map(|Settled { answer: (answer, pause), settled }| (Settled { answer, settled }, pause))
        .unzip();
    (moves, pauses.into_iter().flatten().collect())
}
