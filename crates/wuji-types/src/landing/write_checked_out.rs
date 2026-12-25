use std::fmt;
use std::path::PathBuf;

pub(crate) fn write_checked_out(f: &mut fmt::Formatter<'_>, branch: &str, paths: &[PathBuf]) -> fmt::Result {
    for path in paths {
        writeln!(
            f,
            "{branch} is checked out at {}, so moving it would leave that checkout's files behind the \
             branch",
            path.display()
        )?;
    }
    write!(f, "nothing was pushed or moved")
}
