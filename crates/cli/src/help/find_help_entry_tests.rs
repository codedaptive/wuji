// codechi:test zut
use super::find_help_entry;

#[test]
fn save_is_an_agent_verb() {
    let (group, entry) = find_help_entry("save").expect("save is in the help");
    assert_eq!(group.key, "agent");
    assert_eq!(entry.term, "save \"<sentence>\"");
    assert_eq!(entry.line, "keep your work as a commit");
}

#[test]
fn version_is_in_setup() {
    let (group, entry) = find_help_entry("--version").expect("--version is in the help");
    assert_eq!(group.key, "setup");
    assert_eq!(entry.name, "--version");
}

#[test]
fn restore_backup_is_an_upkeep_verb() {
    let (group, entry) = find_help_entry("restore-backup").expect("restore-backup is in the help");
    assert_eq!(group.key, "folder");
    assert_eq!(entry.name, "restore-backup");
}

#[test]
fn folder_is_its_first_row() {
    let (group, entry) = find_help_entry("folder").expect("folder is in the help");
    assert_eq!(group.key, "folder");
    assert_eq!(entry.term, "folder new <path> --parent <branch> --branch <branch> --paths <path>...");
}

#[test]
fn other_words_are_none() {
    for name in ["nosuch", "", "-h", "--help", "Save", "save ", "help operator", "help landing"] {
        assert_eq!(find_help_entry(name), None, "{name:?}");
    }
}
