use crate::setup_git::setup_git;
use crate::temp_canonical_dir::temp_canonical_dir;
use crate::TestRepo;
use std::io;

impl TestRepo {
    pub fn new_bare() -> io::Result<Self> {
        let (directory, path) = temp_canonical_dir()?;
        let path = path.join("store");
        std::fs::create_dir(&path)?;
        setup_git(&path, &["init", "--bare", "-b", "main", "--object-format=sha1", "."])?;
        setup_git(&path, &["config", "--local", "user.name", "Wuji Test"])?;
        setup_git(&path, &["config", "--local", "user.email", "test@example.invalid"])?;
        Ok(Self { path, directory })
    }
}
