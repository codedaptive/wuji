//! program_help_lines: the usage line, the four groups' headings in order, one row per term padded to the longest
//! term, the fourteen lines about exit codes, the eight lines about tokens saved, then the four lines of the
//! MOOT-aware mode's paragraph.
//! Unit test: the help groups are pure data.
//! The longest term is folder's (74 characters), so every term is padded to 74.

use super::program_help_lines;

const STATUS_ROW: &str = "  status                                                                      where you are, what you changed, \
                          whether your zone moved, anything conflicted, and the next step";
const INSTALL_ROW: &str = "  install, uninstall                                                          place ccwuji and offer skill \
                           wiring; remove what install placed";
const FOLDER_ROW: &str = "  folder zone|request|remove|attempts|keep|drop|refresh|release|widen|narrow  make, refresh and remove zone, request and attempt folders; release a request from its partners; widen a folder for one run, then narrow it";

#[test]
fn the_first_line_is_the_usage() {
    assert_eq!(program_help_lines()[0], "ccwuji <verb> [args] [--json] [--key <operation key>] [--actor <name>]");
}

#[test]
fn the_headings_follow_an_empty_line_in_order() {
    let lines = program_help_lines();
    let headings = lines[..41]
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
fn the_status_row_is_padded_to_the_longest_term() {
    assert_eq!(program_help_lines()[3], STATUS_ROW);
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
fn there_are_forty_one_rows_and_no_trailing_spaces() {
    // 7 agent rows, 9 folder, 15 landing (backup shares one), 4 setup (install shares one): 35. With the usage line
    // and an empty line and a heading per group, 44 lines; then the 14 lines about exit codes, 6 of them rows: 58;
    // then the 8 lines about tokens saved: 66; then the 4 lines of the MOOT-aware mode: 70.
    let lines = program_help_lines();
    assert_eq!(lines.iter().filter(|line| line.starts_with("  ")).count(), 41);
    assert_eq!(lines.len(), 70);
    assert!(lines.iter().all(|line| !line.ends_with(' ')), "{lines:#?}");
}

#[test]
fn the_tokens_saved_lines_follow_the_exit_codes() {
    assert_eq!(
        program_help_lines()[58..66],
        [
            "",
            "Tokens saved: an answer that replaces reading git output opens with a \"[ccwuji] tokens saved\" line,",
            "and its --json carries a \"savings\" object. The number is an upper bound: it counts as if the whole",
            "git output the answer replaces would have been read.",
            "{\"savings_line\": false} in $XDG_CONFIG_HOME/ccwuji/config.json (else ~/.config/ccwuji/config.json)",
            "turns the line off; --json keeps \"savings\".",
            "Only when $CODETEAM_SESSION is set and not empty does each such answer append a line, carrying that session,",
            "to $XDG_STATE_HOME/ccwuji/savings.jsonl (else ~/.local/state/ccwuji/savings.jsonl).",
        ]
    );
}

#[test]
fn the_moot_paragraph_follows_the_tokens_saved_lines() {
    let lines = program_help_lines();
    assert_eq!(lines[66], "");
    assert!(lines[67].starts_with("MOOT-aware mode: "), "{}", lines[67]);
    let paragraph = lines[67..].join(" ");
    let tokens = ["\"moot\": true", "ccwuji init --moot", "CCWUJI_MOOT=1", "mootx01 query write_journal", "CCWUJI_MOOT=0"];
    let at = tokens.map(|token| paragraph.find(token));
    assert!(at.iter().all(Option::is_some) && at.windows(2).all(|pair| pair[0] < pair[1]), "{paragraph}");
}
