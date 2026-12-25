//! cap_refusals: which changed files the size cap leaves out of a snapshot.

use crate::cap_candidate::CapCandidate;
use wuji_types::RefusedFile;

pub(crate) fn cap_refusals(candidates: &[CapCandidate], cap: u64) -> Vec<RefusedFile> {
    candidates
        .iter()
        .filter(|c| !c.in_head && c.size > cap)
        .map(|c| RefusedFile { path: c.path.clone(), size: c.size, cap })
        .collect()
}
