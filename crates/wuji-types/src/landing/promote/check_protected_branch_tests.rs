// codechi:test zut
use super::check_protected_branch;
use crate::PromoteError;

#[test]
fn check_protected_branch_refuses_a_branch_not_in_the_list() {
    let rows: [(&str, &[&str], &str, Option<&str>); 6] = [
        ("listed", &["main", "develop"], "develop", None),
        ("only one listed", &["main"], "main", None),
        ("unlisted", &["main", "develop"], "feature", Some("feature")),
        ("empty list", &[], "main", Some("main")),
        ("prefix is not a match", &["main"], "mai", Some("mai")),
        ("case differs", &["main"], "Main", Some("Main")),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(row, names, branch, refused)| {
            let protected: Vec<String> = names.iter().map(|name| name.to_string()).collect();
            match (check_protected_branch(&protected, branch), refused) {
                (Ok(()), None) => None,
                (Err(PromoteError::NotProtected { branch: got }), Some(want)) if got == *want => None,
                (answer, _) => Some(format!("{row}: {branch:?} expected NotProtected {refused:?}, got {answer:?}")),
            }
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
