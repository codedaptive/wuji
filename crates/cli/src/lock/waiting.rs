//! Progress goes to stderr while the command runs. stdout remains one final report.

use std::io::Write;

use oplog::{LockName, LockRecord};

pub(super) fn waiting(name: &LockName) -> impl FnOnce(&LockRecord) + '_ {
    move |holder| {
        let lock = match name {
            LockName::Join(zone) => format!("join-{zone}"),
            LockName::Folders => "folders".into(),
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
}
