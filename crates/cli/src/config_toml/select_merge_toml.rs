use std::collections::BTreeSet;
use std::path::PathBuf;

type Read = (PathBuf, Option<Result<Vec<(String, String)>, String>>);

pub fn select_merge_toml(legacy: Read, current: Read) -> Read {
    match (&legacy.1, &current.1) {
        (Some(_), None) | (Some(Err(_)), Some(_)) => legacy,
        (Some(Ok(old)), Some(Ok(new))) if old.iter().collect::<BTreeSet<_>>() != new.iter().collect() => {
            let reason = format!("merge.union_tables differs from {}", legacy.0.display());
            (current.0, Some(Err(reason)))
        }
        _ => current,
    }
}
