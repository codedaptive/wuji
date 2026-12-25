// codechi:test zut
use super::program_help_lines;
use crate::savings::savings_help_lines;

const STATUS_ROW: &str = "  status                                                                              where you are, what you changed, \
                          whether your zone moved, anything conflicted, and the next step";
const SAVE_PUSH_ROW: &str = "  save-push [\"<sentence>\"]                                                            push your request's branch to the checkpoint remote and check it is there; \
                             with a sentence, save first";
const INSTALL_ROW: &str = "  install, uninstall                                                                  place ccwuji and offer skill \
                           wiring; remove what install placed";
const FOLDER_ROW: &str = "  folder zone|restart|request|remove|attempts|keep|drop|refresh|release|widen|narrow  make, refresh and remove zone, request and attempt folders; release a request from its partners; widen a folder for one run, then narrow it";

#[test]
fn the_first_line_is_the_usage() {
    assert_eq!(program_help_lines()[0], "ccwuji <verb> [args] [--json] [--key <operation key>] [--actor <name>]");
}

#[test]
fn the_headings_follow_an_empty_line_in_order() {
    let lines = program_help_lines();
    let headings = lines[..48]
        .windows(2)
        .filter(|pair| pair[0].is_empty())
        .map(|pair| pair[1].as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        headings,
        vec![
            "Agent verbs (run in your request folder)",
            "Folder and upkeep verbs (for the harness)",
            "Landing verbs (for the landing script)",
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
    assert!(program_help_lines().iter().any(|line| line == FOLDER_ROW));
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
fn there_are_forty_five_rows_and_no_trailing_spaces() {
    let lines = program_help_lines();
    assert_eq!(lines.iter().filter(|line| line.starts_with("  ")).count(), 45);
    assert_eq!(lines.len(), 75);
    assert!(lines.iter().all(|line| !line.ends_with(' ')), "{lines:#?}");
}

#[test]
fn the_tokens_saved_lines_follow_the_exit_codes() {
    assert_eq!(program_help_lines()[62..71], savings_help_lines());
}

#[test]
fn the_moot_paragraph_follows_the_tokens_saved_lines() {
    let lines = program_help_lines();
    assert_eq!(lines[71], "");
    assert!(lines[72].starts_with("MOOT-aware mode: "), "{}", lines[72]);
    let paragraph = lines[72..].join(" ");
    let tokens = ["\"moot\": true", "ccwuji init --moot", "CCWUJI_MOOT=1", "mootx01 query write_journal", "CCWUJI_MOOT=0"];
    let at = tokens.map(|token| paragraph.find(token));
    assert!(at.iter().all(Option::is_some) && at.windows(2).all(|pair| pair[0] < pair[1]), "{paragraph}");
}
