use crate::{raw_git_output, RawGitOpts};
use std::io;
use std::path::Path;

pub(crate) fn setup_git(path: &Path, args: &[&str]) -> io::Result<()> {
    let opts = RawGitOpts {
        env: vec![("GIT_CONFIG_NOSYSTEM".into(), "1".into()), ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into())],
        ..Default::default()
    };
    let output = raw_git_output(path, args, &opts);
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "git {} in {}: {}: {}", args.join(" "), path.display(), output.status,
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(())
}
