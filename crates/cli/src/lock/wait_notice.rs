use std::io::Write;

use wuji_types::{LockName, LockRecord};

pub(crate) fn wait_notice(name: &LockName, holder: &LockRecord) {
    let lock = match name {
        LockName::Join(zone) => format!("join-{zone}"),
        LockName::Folders => "folders".into(),
        LockName::Folder(id) => format!("folder-{id}"),
        _ => return,
    };
    let _ = writeln!(
        std::io::stderr().lock(),
        "waiting for {lock} held by pid {} on {} for op {} since {} (unix seconds)",
        holder.pid,
        holder.host,
        holder.key,
        holder.since
    );
}
