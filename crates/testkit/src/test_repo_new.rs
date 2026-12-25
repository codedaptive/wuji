use crate::setup_git::setup_git;
use crate::{strip_verbatim_prefix, TestRepo};
use std::io;

impl TestRepo {
    pub fn new() -> io::Result<Self> {
        let directory = tempfile::Builder::new().prefix("wuji-test-").tempdir()?;
        let path = strip_verbatim_prefix(&directory.path().canonicalize()?);
        setup_git(&path, &["init", "-b", "main", "--object-format=sha1"])?;
        setup_git(&path, &["config", "--local", "user.name", "Wuji Test"])?;
        setup_git(&path, &["config", "--local", "user.email", "test@example.invalid"])?;
        Ok(Self { path, directory })
    }
}
