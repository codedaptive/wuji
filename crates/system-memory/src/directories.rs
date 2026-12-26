use crate::state::State;
use crate::Node;
use std::io::{self, ErrorKind};
use std::path::Path;

impl State {
    pub fn directories(&mut self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            self.refuse_marked(parent)?;
        }
        let mut missing = Vec::new();
        for dir in path.ancestors() {
            match self.tree.get(dir) {
                Some(Node::Folder(_)) => break,
                Some(_) => return Err(ErrorKind::NotADirectory.into()),
                None if !dir.as_os_str().is_empty() => missing.push(dir),
                None => break,
            }
        }
        self.tree.extend(missing.into_iter().map(|dir| (dir.to_owned(), Node::Folder(0))));
        Ok(())
    }
}
