// codechi:test zit
use std::path::PathBuf;

use super::{parse_folder_args, FolderCommand};

fn parse(words: &[&str]) -> Result<FolderCommand, String> {
    parse_folder_args(&words.iter().map(ToString::to_string).collect::<Vec<_>>())
}

#[test]
fn remove_takes_one_path_and_at_most_one_of_drop_or_force() {
    let remove = |drop, force| Ok(FolderCommand::Remove { path: PathBuf::from("/w/fix"), drop, force });
    let rows: Vec<(&[&str], Result<FolderCommand, String>)> = vec![
        (&["remove", "/w/fix"], remove(false, false)),
        (&["remove", "--drop", "/w/fix"], remove(true, false)),
        (&["remove", "/w/fix", "--drop"], remove(true, false)),
        (&["remove", "--force", "/w/fix"], remove(false, true)),
        (&["remove", "/w/fix", "--force"], remove(false, true)),
        (&["remove", "--drop", "/w/fix", "--drop"], Err("--drop is given twice".to_string())),
        (&["remove", "--force", "/w/fix", "--force"], Err("--force is given twice".to_string())),
        (&["remove", "--drop", "/w/fix", "--force"], Err("--force and --drop cannot be given together".to_string())),
        (&["remove", "--force", "/w/fix", "--drop"], Err("--force and --drop cannot be given together".to_string())),
        (&["remove", "--drop"], Err("folder remove needs <path>".to_string())),
        (&["remove", "/w/fix", "--keep"], Err("unknown folder remove argument \"--keep\"".to_string())),
        (&["remove"], Err("folder remove needs <path>".to_string())),
        (&["remove", "/w/a", "/w/b"], Err("unexpected word \"/w/b\" in folder remove".to_string())),
    ];
    for (words, expected) in rows {
        assert_eq!(parse(words), expected, "{words:?}");
    }
}

#[test]
fn refresh_reaches_its_parser() {
    assert_eq!(
        parse(&["refresh", "/w/zone", "--with", "web"]),
        Ok(FolderCommand::Refresh { path: PathBuf::from("/w/zone"), partners: vec!["web".to_string()] })
    );
}

#[test]
fn release_widen_and_narrow_take_a_folder_and_widen_its_paths() {
    let rows: Vec<(&[&str], Result<FolderCommand, String>)> = vec![
        (&["release", "/w/r"], Ok(FolderCommand::Release { path: PathBuf::from("/w/r") })),
        (&["release"], Err("folder release needs <path>".to_string())),
        (&["release", "/w/r", "extra"], Err("unexpected word \"extra\" in folder release".to_string())),
        (&["narrow", "/w/r"], Ok(FolderCommand::Narrow { path: PathBuf::from("/w/r") })),
        (&["narrow"], Err("folder narrow needs <path>".to_string())),
        (&["narrow", "/w/r", "extra"], Err("unexpected word \"extra\" in folder narrow".to_string())),
        (
            &["widen", "/w/r", "src", "docs"],
            Ok(FolderCommand::Widen {
                path: PathBuf::from("/w/r"),
                paths: vec!["src".to_string(), "docs".to_string()],
            }),
        ),
    ];
    for (words, expected) in rows {
        assert_eq!(parse(words), expected, "{words:?}");
    }
}

#[test]
fn attempts_takes_a_positive_count_and_a_dir() {
    assert_eq!(
        parse(&["attempts", "3", "/w/tries"]),
        Ok(FolderCommand::Attempts { n: 3, dir: PathBuf::from("/w/tries") })
    );
    assert_eq!(
        parse(&["attempts", "4294967295", "/w/tries"]),
        Ok(FolderCommand::Attempts { n: 4_294_967_295, dir: PathBuf::from("/w/tries") })
    );
    assert_eq!(parse(&["attempts", "3"]), Err("folder attempts needs <n> <dir>".to_string()));
}

#[test]
fn attempts_refuses_zero_and_counts_not_written_plainly() {
    for word in ["0", "03", "+3", "three", "4294967296", "3.0"] {
        assert_eq!(
            parse(&["attempts", word, "/w/tries"]),
            Err(format!("<n> is a whole number from 1 to 4294967295, not {word:?}")),
            "{word}"
        );
    }
    assert_eq!(parse(&["attempts", "-3", "/w/tries"]), Err("unknown folder attempts argument \"-3\"".to_string()));
}

#[test]
fn keep_takes_one_positive_count() {
    assert_eq!(parse(&["keep", "2"]), Ok(FolderCommand::Keep { k: 2 }));
    assert_eq!(parse(&["keep", "0"]), Err("<k> is a whole number from 1 to 4294967295, not \"0\"".to_string()));
    assert_eq!(parse(&["keep"]), Err("folder keep needs <k>".to_string()));
    assert_eq!(parse(&["keep", "1", "2"]), Err("unexpected word \"2\" in folder keep".to_string()));
}

#[test]
fn drop_takes_no_words() {
    assert_eq!(parse(&["drop"]), Ok(FolderCommand::Drop));
    assert_eq!(parse(&["drop", "1"]), Err("unexpected word \"1\" in folder drop".to_string()));
}
