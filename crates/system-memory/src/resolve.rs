use crate::state::State;
use crate::Node;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

impl State {
    pub fn resolve(&self, path: &Path, follow_last: bool) -> io::Result<PathBuf> {
        let mut result = path.to_owned();
        for _ in 0..=40 {
            let mut next = None;
            for prefix in result.ancestors().skip(usize::from(!follow_last)) {
                match self.tree.get(prefix) {
                    Some(Node::Link(target, _)) => {
                        let mut dest = prefix.parent().unwrap_or(Path::new("")).join(target);
                        dest.extend(result.iter().skip(prefix.iter().count()));
                        next = Some(dest);
                        break;
                    }
                    Some(Node::File(_, _, _)) if prefix != result => return Err(ErrorKind::NotADirectory.into()),
                    _ => {}
                }
            }
            match next {
                Some(path) => result = path,
                None => return Ok(result),
            }
        }
        Err(io::Error::other("too many symbolic links"))
    }
}
