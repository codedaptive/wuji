use std::path::Path;
use wuji_api::LockFiles;
use super::file_name::file_name;
use super::lock_file_kind::LockFileKind;
use super::lock_member_kind::lock_member_kind;
use super::order::Order;
use super::ticket_order::ticket_order;
use wuji_types::LockError;

pub(super) fn orders(files: &dyn LockFiles, lock: &Path) -> Result<Vec<Order>, LockError> {
    let name = file_name(lock)?;
    let listed = files.list()?;
    let mut orders = Vec::new();
    for file in &listed {
        if lock_member_kind(files, &listed, file, name)? == Some(LockFileKind::Ticket) {
            orders.extend(ticket_order(file));
        }
    }
    Ok(orders)
}
