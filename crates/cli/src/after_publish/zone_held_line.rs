//! zone_held_line: the line after-publish gives a zone it left out because its join lock is held (SPEC-cli 06).

use wuji_types::LockRecord;

/// `zone <z> not moved: join-<z> is held by pid <pid> on <host> since <since> (unix seconds)`.
pub fn zone_held_line(zone: &str, holder: &LockRecord) -> String {
    format!(
        "zone {zone} not moved: join-{zone} is held by pid {} on {} since {} (unix seconds)",
        holder.pid, holder.host, holder.since
    )
}
