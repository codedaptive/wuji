use std::{fs, path::PathBuf, sync::atomic::{AtomicU64, Ordering}};

pub struct OwnDir(pub PathBuf);
impl OwnDir {
    pub fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!("wuji-cli-validation-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&path) { Ok(()) => return Self(wuji_types::git_path(&path.canonicalize().unwrap())), Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue, Err(e) => panic!("temp directory: {e}") }
        }
    }
}
impl Drop for OwnDir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
