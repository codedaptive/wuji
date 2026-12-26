// codechi:test zut

use super::backup_prefix;

#[test]
fn names_the_host_under_refs_wuji_backup() {
    assert_eq!(backup_prefix("h1").ok(), Some("refs/wuji-backup/h1/".to_string()));
}

#[test]
fn keeps_a_dotted_host_name_whole() {
    assert_eq!(backup_prefix("box.local").ok(), Some("refs/wuji-backup/box.local/".to_string()));
}
