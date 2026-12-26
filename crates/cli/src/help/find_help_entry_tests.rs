// codechi:test zut
use super::{find_help_entry, verb_rows};

fn first_group(name: &str) -> Option<&'static str> {
    verb_rows(name).next().map(|(group, _)| group.key)
}

#[test]
fn save_is_an_agent_verb() {
    let entry = find_help_entry("save").expect("save is in the help");
    assert_eq!(first_group("save"), Some("agent"));
    assert_eq!(entry.term, "save \"<sentence>\"");
    assert_eq!(entry.line, "keep your work as a commit");
}

#[test]
fn version_is_in_setup() {
    let entry = find_help_entry("--version").expect("--version is in the help");
    assert_eq!(first_group("--version"), Some("setup"));
    assert_eq!(entry.name, "--version");
}

#[test]
fn restore_backup_is_an_upkeep_verb() {
    let entry = find_help_entry("restore-backup").expect("restore-backup is in the help");
    assert_eq!(first_group("restore-backup"), Some("folder"));
    assert_eq!(entry.name, "restore-backup");
}

#[test]
fn folder_is_its_first_row() {
    let entry = find_help_entry("folder").expect("folder is in the help");
    assert_eq!(entry.term, "folder new <path> --parent <branch> --branch <branch> --paths <path>...");
}

#[test]
fn other_words_are_none() {
    for name in ["nosuch", "", "-h", "--help", "Save", "save ", "help operator", "help landing"] {
        assert_eq!(find_help_entry(name), None, "{name:?}");
    }
}
