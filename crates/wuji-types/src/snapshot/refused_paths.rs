use crate::at_or_under;
use crate::named_roots;
use crate::refusing_pattern;
use crate::{RefusedPath, SaveRule, SavedChange, SavedPath};
use std::path::PathBuf;

pub fn refused_paths(rule: &SaveRule, saved: &[SavedPath]) -> Vec<RefusedPath> {
    let roots = named_roots(&rule.named);
    saved
        .iter()
        .filter_map(|entry| {
            let why = if roots.is_empty() { unnamed_why(rule, entry) } else { named_why(rule, &roots, entry) }?;
            Some(RefusedPath { path: entry.path.clone(), why })
        })
        .collect()
}

fn unnamed_why(rule: &SaveRule, entry: &SavedPath) -> Option<String> {
    if !rule.allowed.is_empty() && !at_or_under(&entry.path, &rule.allowed) {
        return Some("outside the request's paths".to_string());
    }
    pattern_why(rule, entry)
}

fn named_why(rule: &SaveRule, roots: &[PathBuf], entry: &SavedPath) -> Option<String> {
    if !at_or_under(&entry.path, roots) || roots.contains(&entry.path) {
        return None;
    }
    pattern_why(rule, entry)
}

fn pattern_why(rule: &SaveRule, entry: &SavedPath) -> Option<String> {
    if entry.change == SavedChange::Deleted {
        return None;
    }
    Some(format!("matches {}", refusing_pattern(&rule.refuse, &entry.path)?))
}
