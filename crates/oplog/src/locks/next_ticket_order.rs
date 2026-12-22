use super::order::Order;

pub(super) fn next_ticket_order(waiting: &[Order], nonce: [u8; 16]) -> Option<Order> {
    let last = waiting.iter().map(|&(number, _)| number).max().unwrap_or(0);
    Some((last.checked_add(1)?, u128::from_be_bytes(nonce)))
}
