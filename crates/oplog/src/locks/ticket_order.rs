use super::order::Order;

pub(super) fn ticket_order(file: &str) -> Option<Order> {
    let (_, id) = file.rsplit_once(".wait-")?;
    let (number, nonce) = id.split_once('-')?;
    if nonce.len() != 32 {
        return None;
    }
    Some((number.parse().ok()?, u128::from_str_radix(nonce, 16).ok()?))
}
