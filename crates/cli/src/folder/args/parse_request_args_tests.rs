// codechi:test rit
//! parse_request_args: request's names, path, --paths and --with partners into a FolderCommand::Request, and each
//! word it refuses.

use std::path::PathBuf;

use wuji_types::PartnerName;

use super::{parse_folder_args, FolderCommand};

fn parse(words: &[&str]) -> Result<FolderCommand, String> {
    parse_folder_args(&words.iter().map(ToString::to_string).collect::<Vec<_>>())
}

#[test]
fn request_takes_its_names_path_and_every_word_after_paths() {
    assert_eq!(
        parse(&["request", "core", "fix-1", "/w/fix", "--paths", "src/a", "docs"]),
        Ok(FolderCommand::Request {
            zone: "core".to_string(),
            request: "fix-1".to_string(),
            path: PathBuf::from("/w/fix"),
            paths: vec!["src/a".to_string(), "docs".to_string()],
            partners: Vec::new(),
        })
    );
}

fn request(paths: &[&str], partners: &[&str]) -> FolderCommand {
    FolderCommand::Request {
        zone: "core".to_string(),
        request: "fix-1".to_string(),
        path: PathBuf::from("/w/fix"),
        paths: paths.iter().map(ToString::to_string).collect(),
        partners: partners
            .iter()
            .map(|given| match given.split_once('/') {
                Some((zone, request)) => PartnerName { zone: zone.to_string(), request: Some(request.to_string()) },
                None => PartnerName { zone: given.to_string(), request: None },
            })
            .map(|name| crate::args::CutPartner { name, pin: None })
            .collect(),
    }
}

#[test]
fn request_takes_with_partners_in_order_before_or_after_paths() {
    let rows: Vec<(&[&str], Result<FolderCommand, String>)> = vec![
        (
            &["request", "core", "fix-1", "/w/fix", "--paths", "src/a", "--with", "web"],
            Ok(request(&["src/a"], &["web"])),
        ),
        (
            &["request", "core", "fix-1", "/w/fix", "--with=web", "--paths", "src/a", "docs"],
            Ok(request(&["src/a", "docs"], &["web"])),
        ),
        (
            &["request", "core", "fix-1", "/w/fix", "--with", "web", "--paths", "src/a", "--with=ui", "--with", "db"],
            Ok(request(&["src/a"], &["web", "ui", "db"])),
        ),
        (
            &["request", "core", "fix-1", "/w/fix", "--paths", "src/a", "--with", "web/fix-2", "--with=ui"],
            Ok(request(&["src/a"], &["web/fix-2", "ui"])),
        ),
    ];
    for (words, expected) in rows {
        assert_eq!(parse(words), expected, "{words:?}");
    }
}

#[test]
fn request_refuses_a_with_missing_empty_dashed_repeated_or_its_own_zone_or_request() {
    let rows: Vec<(&[&str], &str)> = vec![
        (&["request", "core", "fix-1", "/w/fix", "--paths", "a", "--with"], "--with needs <zone> or <zone>/<request>"),
        (
            &["request", "core", "fix-1", "/w/fix", "--paths", "a", "--with="],
            "--with= needs <zone> or <zone>/<request>",
        ),
        (
            &["request", "core", "fix-1", "/w/fix", "--paths", "a", "--with", ""],
            "--with needs <zone> or <zone>/<request>",
        ),
        (&["request", "core", "fix-1", "/w/fix", "--with", "--paths", "a"], "--with needs <zone> or <zone>/<request>"),
        (
            &["request", "core", "fix-1", "/w/fix", "--paths", "a", "--with", "-x"],
            "--with needs <zone> or <zone>/<request>, not \"-x\"",
        ),
        (
            &["request", "core", "fix-1", "/w/fix", "--paths", "a", "--with", "web", "--with=web"],
            "--with web: zone web is named twice",
        ),
        (
            &["request", "core", "fix-1", "/w/fix", "--paths", "a", "--with", "web", "--with", "web/other"],
            "--with web/other: zone web is named twice",
        ),
        (
            &["request", "core", "fix-1", "/w/fix", "--paths", "a", "--with", "core"],
            "--with core: zone core cannot be its own partner",
        ),
        (
            &["request", "core", "fix-1", "/w/fix", "--paths", "a", "--with", "core/other"],
            "--with core/other: zone core cannot be its own partner",
        ),
        (&["request", "core", "fix-1", "/w/fix", "--paths", "--with", "web"], "--paths needs at least one path"),
        (
            &["request", "core", "fix-1", "/w/fix", "--paths", "a", "--with", "web", "b"],
            "unexpected word \"b\" in folder request",
        ),
        (
            &["request", "core", "--with", "web", "fix-1", "/w/fix", "--paths", "a"],
            "unknown folder request argument \"--with\"",
        ),
    ];
    for (words, expected) in rows {
        assert_eq!(parse(words), Err(expected.to_string()), "{words:?}");
    }
}

#[test]
fn request_refuses_without_paths_with_none_after_it_or_given_twice() {
    assert_eq!(
        parse(&["request", "core", "fix-1", "/w/fix"]),
        Err("folder request needs --paths <path>...".to_string())
    );
    assert_eq!(
        parse(&["request", "core", "fix-1", "/w/fix", "--paths"]),
        Err("--paths needs at least one path".to_string())
    );
    assert_eq!(
        parse(&["request", "core", "fix-1", "/w/fix", "--paths", "a", "--paths", "b"]),
        Err("--paths is given twice".to_string())
    );
}

#[test]
fn request_refuses_start_a_dashed_path_and_a_missing_name() {
    assert_eq!(
        parse(&["request", "core", "fix-1", "/w/fix", "--paths", "a", "--start", "main"]),
        Err("unknown folder request argument \"--start\"".to_string())
    );
    assert_eq!(
        parse(&["request", "core", "/w/fix", "--paths", "a"]),
        Err("folder request needs <zone> <request> <path>".to_string())
    );
}

#[test]
fn pins_are_cut_only_and_count_as_their_zone() {
    let args = ["request", "core", "r", "/w", "--paths", "src", "--with=web@abc1234"];
    let FolderCommand::Request { partners, .. } = parse(&args).unwrap() else { panic!() };
    assert_eq!(partners[0].pin.as_deref(), Some("abc1234"));
    for partner in ["web", "web/r", "web@abcd"] {
        assert!(parse(&[&args[..], &["--with", partner]].concat()).is_err());
    }
    for partner in ["core@abcd", "web@", "@abcd", "web@HEAD", "web/r@abcd", "web@abcd@1234"] {
        assert!(parse(&[&args[..6], &["--with", partner]].concat()).is_err());
    }
    assert!(parse(&["refresh", "/w", "--with=web@abc1234"]).is_err());
}
