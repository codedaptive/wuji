use std::path::Path;
use wuji_api::LockFiles;
use super::file_name::file_name;
use super::order::Order;
use super::ticket_order::ticket_order;
use super::ticket_path::ticket_path;
use super::LockError;

pub(super) fn orders(files: &dyn LockFiles, lock: &Path) -> Result<Vec<Order>, LockError> {
    let name = file_name(lock)?;
    let mut orders = Vec::new();
    for file in files.list()? {
        let Some((prefix, _)) = file.rsplit_once(".wait-") else { continue };
        if !prefix.eq_ignore_ascii_case(name) {
            continue;
        }
        let Some((n, nonce)) = ticket_order(&file) else { continue };
        if prefix == name || files.read(file_name(&ticket_path(lock, (n, nonce)))?)?.is_some() {
            orders.push((n, nonce));
        }
    }
    Ok(orders)
}
