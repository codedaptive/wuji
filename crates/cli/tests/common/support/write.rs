use std::{fs, path::Path};

pub fn write(root: &Path, name: &str, bytes: &[u8]) { let path = root.join(name); fs::create_dir_all(path.parent().unwrap()).unwrap(); fs::write(path, bytes).unwrap(); }
