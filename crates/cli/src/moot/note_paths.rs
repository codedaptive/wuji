//! note_paths: keeps the paths of overlap's pairs, for the MOOT-aware mode (SPEC-cli 01).
//! No unit test: it writes the process-wide NOTED_PATHS; the integration target crates/cli/tests/moot_runs covers it
//! through the ccwuji binary (an overlap with a collision).

use super::NOTED_PATHS;

/// Appends each pair's paths, as display text, to NOTED_PATHS, each path once, in the order first met. A poisoned
/// lock is ignored: the paths are dropped and nothing panics.
pub fn note_paths(pairs: &[wuji_types::OverlapPair]) {
    let Ok(mut noted) = NOTED_PATHS.lock() else {
        return;
    };
    for path in pairs.iter().flat_map(|pair| &pair.paths) {
        let text = path.display().to_string();
        if !noted.contains(&text) {
            noted.push(text);
        }
    }
}
