// codechi:test zut

use super::names_no_commit_line;

#[test]
fn names_no_commit_line_quotes_the_word_as_written() {
    assert_eq!(
        names_no_commit_line("nosuch~3"),
        "\"nosuch~3\" names no commit in this repository; nothing was read or written"
    );
}
