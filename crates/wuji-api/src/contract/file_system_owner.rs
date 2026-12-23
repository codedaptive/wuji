use crate::FileSystem;
use std::path::Path;

pub trait FileSystemOwner {
    fn file_system(&self) -> &dyn FileSystem;
    fn root(&self) -> &Path;
    fn make_link(&self, target: &Path, link: &Path);
}
