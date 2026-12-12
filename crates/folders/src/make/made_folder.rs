use std::path::PathBuf;

pub(crate) struct MadeFolder {
    pub(crate) git_dir: PathBuf,
    pub(crate) refill: bool,
}
