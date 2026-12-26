use std::path::{Path, PathBuf};

use crate::git_reads_absolute;

pub fn resolve_chain(chain: &str, top: &Path) -> PathBuf {
    if git_reads_absolute(chain, cfg!(windows)) {
        PathBuf::from(chain)
    } else {
        top.join(chain)
    }
}
