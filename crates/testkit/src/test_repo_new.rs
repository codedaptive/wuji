use crate::setup_git::setup_git;
use crate::temp_canonical_dir::temp_canonical_dir;
use crate::TestRepo;
use std::io;

impl TestRepo {
    pub fn new() -> io::Result<Self> {
        let (directory, path) = temp_canonical_dir()?;
        setup_git(&path, &["init", "-b", "main", "--object-format=sha1"])?;
        setup_git(&path, &["config", "--local", "user.name", "Wuji Test"])?;
        setup_git(&path, &["config", "--local", "user.email", "test@example.invalid"])?;
        Ok(Self { path, directory })
    }
}
