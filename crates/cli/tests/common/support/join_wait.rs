use std::{fs, path::Path};

pub fn join_wait(common: &Path, seconds: u64) {
    let path = common.join("wuji/config.json");
    let text = fs::read_to_string(&path).unwrap();
    assert!(!text.contains("\"join_wait_seconds\""));
    fs::write(path, text.replacen('{', &format!("{{\"join_wait_seconds\":{seconds},"), 1)).unwrap();
}
