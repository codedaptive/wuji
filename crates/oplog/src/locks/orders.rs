use std::fs;
use std::io;
use std::path::Path;

use super::io_error::io_error;
use super::order::Order;
use super::ticket_path::ticket_path;
use super::LockError;

pub(super) fn orders(lock: &Path) -> Result<Vec<Order>, LockError> {
    let dir = lock
        .parent()
        .ok_or_else(|| io_error(lock, io::Error::other("lock path has no parent")))?;
    let name = lock
        .file_name()
        .ok_or_else(|| io_error(lock, io::Error::other("lock path has no file name")))?
        .to_string_lossy();
    let mut orders = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| io_error(dir, e))? {
        let file = entry.map_err(|e| io_error(dir, e))?.file_name();
        let Some((prefix, id)) = file.to_str().and_then(|s| s.rsplit_once(".wait-")) else {
            continue;
        };
        if !prefix.eq_ignore_ascii_case(&name) {
            continue;
        }
        let Some((n, nonce)) = id.split_once('-') else { continue };
        if nonce.len() != 32 {
            continue;
        }
        let (Ok(n), Ok(nonce)) = (n.parse(), u128::from_str_radix(nonce, 16)) else {
            continue;
        };
        if prefix == name
            || ticket_path(lock, (n, nonce))
                .try_exists()
                .map_err(|e| io_error(lock, e))?
        {
            orders.push((n, nonce));
        }
    }
    Ok(orders)
}
