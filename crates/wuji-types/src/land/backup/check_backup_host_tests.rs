// codechi:test zut
use super::check_backup_host;
use crate::BackupError;

#[test]
fn check_backup_host_refuses_an_empty_host_or_one_with_a_slash() {
    let rows: [(&str, &str, Option<&str>); 7] = [
        ("plain", "h1", None),
        ("dotted", "box.local", None),
        ("space inside", "a b", None),
        ("backslash inside", "a\\b", None),
        ("empty", "", Some("")),
        ("slash inside", "a/b", Some("a/b")),
        ("only a slash", "/", Some("/")),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(row, host, refused)| match (check_backup_host(host), refused) {
            (Ok(()), None) => None,
            (Err(BackupError::BadHost(got)), Some(want)) if got == *want => None,
            (answer, _) => Some(format!("{row}: {host:?} expected BadHost {refused:?}, got {answer:?}")),
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
