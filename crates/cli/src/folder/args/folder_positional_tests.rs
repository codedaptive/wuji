// codechi:test zit
//! folder_positional: the positional words a sub-verb refuses.

use super::{parse_folder_args, FolderCommand};

fn parse(words: &[&str]) -> Result<FolderCommand, String> {
    parse_folder_args(&words.iter().map(ToString::to_string).collect::<Vec<_>>())
}

#[test]
fn an_empty_word_is_refused() {
    assert_eq!(parse(&["remove", ""]), Err("unknown folder remove argument \"\"".to_string()));
}
