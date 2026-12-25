use crate::support::Owner;
use std::path::Path;

impl Owner {
    pub fn make_junction(&self, target: &Path, link: &Path) {
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .status()
            .unwrap();
        assert!(status.success(), "mklink /J: {status}");
    }
}
