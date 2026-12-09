//! Display for ZoneResolveError: each refusal says why and names what it carries, and the refusals made before
//! anything moved say so.

use crate::after_publish::ZoneResolveError;
use gitio::Oid;
use std::fmt;

impl fmt::Display for ZoneResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ZoneResolveError::Git(e) => write!(f, "zone resolve git: {e}"),
            ZoneResolveError::Join(e) => write!(f, "zone resolve replay: {e}; the zone was not moved"),
            ZoneResolveError::Oplog(e) => write!(f, "zone resolve op log: {e}"),
            ZoneResolveError::Op(record) => write!(
                f,
                "op {} (key {}) moved nothing: a ref was not at its expected value or the key is already done in the \
                 op log; the state was kept, so run the resolve again",
                record.op_id, record.key
            ),
            ZoneResolveError::StillMarked { files } => {
                write!(f, "conflict markers remain; the zone was not moved:")?;
                for file in files {
                    let lines: Vec<String> = file.lines.iter().map(ToString::to_string).collect();
                    write!(f, "\n  {} (lines {})", file.path.display(), lines.join(", "))?;
                }
                write!(f, "\nremove them, then run the resolve again")
            }
            ZoneResolveError::StateStale { state, refname, expected, actual } => write!(
                f,
                "{refname} is {}, not {} as the paused replay left it, so {} no longer describes the zone; it was kept \
                 and nothing was moved",
                at(actual.as_ref()),
                at(expected.as_ref()),
                state.display()
            ),
            ZoneResolveError::NothingToResolve { state } => write!(
                f,
                "nothing to resolve: {} does not exist, so no zone replay is paused in this folder",
                state.display()
            ),
            ZoneResolveError::NotOurs { path, reason } => write!(
                f,
                "{} is not a zone replay state land wrote: {reason}; it was kept and nothing was moved",
                path.display()
            ),
            ZoneResolveError::Write(e) => write!(f, "zone resolve state: {e}"),
            ZoneResolveError::Files(e) => write!(f, "zone resolve files: {e}"),
            ZoneResolveError::Tree(e) => write!(f, "zone resolve tree: {e}; the zone was not moved"),
            ZoneResolveError::Unencodable { path } => write!(
                f,
                "path {} is not UTF-8 and cannot be written without loss; the state was not written",
                path.display()
            ),
        }
    }
}

/// "at <id>", or "absent" for a ref that does not exist.
fn at(value: Option<&Oid>) -> String {
    value.map_or_else(|| "absent".to_string(), |id| format!("at {id}"))
}
