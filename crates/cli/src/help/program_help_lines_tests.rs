// codechi:test zut
use super::program_help_lines;
use crate::savings::savings_help_lines;

const STATUS_ROW: &str = "  status                                                                                              where you are: your branch, its parent, what you changed, whether the parent moved, anything conflicted, and the next step";
const SAVE_PUSH_ROW: &str = "  save-push [\"<sentence>\"]                                                                            push your branch to the checkpoint remote and check it is there; with a sentence, save first";
const INSTALL_ROW: &str = "  install, uninstall                                                                                  place ccwuji and offer skill wiring; remove what install placed";
const FOLDER_NEW_ROW: &str = "  folder new <path> --parent <branch> --branch <branch> --paths <path>...                             make a sparse checkout on a new branch from its parent";

#[test]
fn the_first_line_is_the_usage() {
    assert_eq!(program_help_lines()[0], "ccwuji <verb> [args] [--json] [--key <operation key>] [--actor <name>]");
}

#[test]
fn the_headings_follow_an_empty_line_in_order() {
    let lines = program_help_lines();
    let headings = lines[..55]
        .windows(2)
        .filter(|pair| pair[0].is_empty())
        .map(|pair| pair[1].as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        headings,
        vec![
            "Folder verbs (run in your folder)",
            "Making folders, publishing and upkeep",
            "Zone and landing verbs (they leave once every caller has cut over; SPEC-separation)",
            "Setup",
        ]
    );
}

#[test]
fn the_agent_rows_are_padded_to_the_longest_term() {
    let lines = program_help_lines();
    for (index, row) in [(3, STATUS_ROW), (5, SAVE_PUSH_ROW)] {
        assert_eq!(lines[index], row, "row {index}");
    }
}

#[test]
fn the_longest_term_has_two_spaces_before_its_line() {
    assert!(program_help_lines().iter().any(|line| line == "  add-release (--feature|--major|--version <X.Y>) [--from ...]... [--policy-at <commit>] [--dry-run]  open a release line's branches from .wuji/release.toml, locally and on its remotes; it never moves an existing branch (ADR 0131)"));
    assert!(program_help_lines().iter().any(|line| line == FOLDER_NEW_ROW));
}

#[test]
fn install_and_uninstall_share_one_row() {
    let lines = program_help_lines();
    assert_eq!(lines.iter().filter(|line| *line == INSTALL_ROW).count(), 1);
    assert_eq!(lines.iter().filter(|line| line.contains("uninstall")).count(), 1);
}

#[test]
fn backup_and_restore_backup_share_one_row() {
    let lines = program_help_lines();
    assert_eq!(lines.iter().filter(|line| line.contains("restore-backup")).count(), 1);
}

#[test]
fn there_are_fifty_one_rows_and_no_trailing_spaces() {
    let lines = program_help_lines();
    assert_eq!(lines.iter().filter(|line| line.starts_with("  ")).count(), 51);
    assert_eq!(lines.len(), 81);
    assert!(lines.iter().any(|line| line.starts_with("  config-relocate  ")));
    assert!(lines.iter().all(|line| !line.ends_with(' ')), "{lines:#?}");
}

#[test]
fn the_tokens_saved_lines_follow_the_exit_codes() {
    assert_eq!(program_help_lines()[68..77], savings_help_lines());
}

#[test]
fn the_moot_paragraph_follows_the_tokens_saved_lines() {
    let lines = program_help_lines();
    assert_eq!(lines[77], "");
    assert!(lines[78].starts_with("MOOT-aware mode: "), "{}", lines[78]);
    let paragraph = lines[78..].join(" ");
    let tokens = ["\"moot\": true", "ccwuji init --moot", "CCWUJI_MOOT=1", "mootx01 query write_journal", "CCWUJI_MOOT=0"];
    let at = tokens.map(|token| paragraph.find(token));
    assert!(at.iter().all(Option::is_some) && at.windows(2).all(|pair| pair[0] < pair[1]), "{paragraph}");
}
