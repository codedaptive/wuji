//! Clears a macOS immutable flag even when a test panics.

pub struct ClearImmutable(pub std::path::PathBuf);

impl Drop for ClearImmutable {
    fn drop(&mut self) {
        let status = std::process::Command::new("/usr/bin/chflags").arg("nouchg").arg(&self.0).status();
        if !std::thread::panicking() {
            assert!(status.unwrap().success(), "failed to clear immutable flag");
        }
    }
}
