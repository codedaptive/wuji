use super::order::Order;
use wuji_api::PidProbe;
use wuji_types::{decide_lock_staleness, LockError, LockRecord, LockStaleness};

pub(super) fn predecessor(
    mine: Order,
    mut queue: Vec<Order>,
    host: &str,
    probe: &dyn PidProbe,
    mut read: impl FnMut(Order) -> Result<Option<LockRecord>, LockError>,
    mut remove: impl FnMut(Order) -> Result<(), LockError>,
) -> Result<Option<LockRecord>, LockError> {
    queue.sort_unstable();
    for order in queue.into_iter().take_while(|order| *order < mine) {
        let Some(first) = read(order)? else { continue };
        if decide_lock_staleness(&first, host, probe.pid_state(first.pid)) == LockStaleness::Held {
            return Ok(Some(first));
        }
        remove(order)?;
    }
    Ok(None)
}
