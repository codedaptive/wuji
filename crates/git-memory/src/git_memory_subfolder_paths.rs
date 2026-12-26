use crate::GitMemory;
use std::path::Path;
use wuji_types::{path_text, GitError};

impl GitMemory {
    pub(crate) fn subfolder_paths(
        &self, folder: &Path, key: &Path, paths: &[String], args: &[&str],
    ) -> Result<Vec<String>, GitError> {
        let real = self.files.as_ref().map_or_else(|| folder.to_owned(), |files| files.0.realpath_forgiving(folder));
        let below = real.strip_prefix(key).or_else(|_| folder.strip_prefix(key)).unwrap_or(Path::new(""));
        if below.as_os_str().is_empty() {
            return Ok(paths.to_vec());
        }
        if let Some(path) = paths.iter().find(|path| path.starts_with('/')) {
            return Err(GitError {
                args: args.iter().map(|arg| arg.to_string()).chain(paths.iter().cloned()).collect(),
                code: Some(128),
                stderr: format!("fatal: '{path}' is outside repository at '{}'", key.display()),
            });
        }
        let prefix = path_text(below)?;
        Ok(paths.iter().map(|path| format!("{prefix}/{path}")).collect())
    }
}
