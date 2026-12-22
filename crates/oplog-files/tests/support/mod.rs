// codechi:test zit
use std::path::PathBuf;
use std::fs;
use oplog_files::Files;

pub struct Owner {
    pub common: PathBuf,
    pub files: Files,
}

impl Owner {
    pub fn fresh() -> Self {
        let mut random = [0; 16];
        getrandom::fill(&mut random).unwrap();
        let common = std::env::temp_dir().join(format!("wuji-files-{:032x}", u128::from_le_bytes(random)));
        fs::create_dir(&common).unwrap();
        Self { files: Files::at(&common), common }
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.common).unwrap();
    }
}
