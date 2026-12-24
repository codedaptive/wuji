use crate::after_publish::{ZoneMove, ZoneReplayPause};
use wuji_types::Settled;

pub(crate) fn split_pauses(
    moves: Vec<Settled<(ZoneMove, Option<ZoneReplayPause>)>>,
) -> (Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>) {
    let (moves, pauses): (Vec<_>, Vec<_>) = moves
        .into_iter()
        .map(|Settled { answer: (answer, pause), settled }| (Settled { answer, settled }, pause))
        .unzip();
    (moves, pauses.into_iter().flatten().collect())
}
