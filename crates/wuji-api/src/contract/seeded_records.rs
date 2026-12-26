use std::path::PathBuf;

pub struct SeededRecords<R> {
    pub records: R,
    pub folder: PathBuf,
    pub git_dir: PathBuf,
}
