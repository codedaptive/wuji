// codechi:test zut
use std::path::PathBuf;

use super::{parse_new_args, FolderCommand};

fn new(paths: &[&str]) -> Result<FolderCommand, &'static str> {
    Ok(FolderCommand::New {
        path: PathBuf::from("../a"),
        parent: "main".to_string(),
        branch: "work-a".to_string(),
        paths: paths.iter().map(ToString::to_string).collect(),
    })
}

#[test]
fn parse_new_args_cases() {
    let rows: Vec<(&str, Result<FolderCommand, &str>)> = vec![
        ("../a --parent main --branch work-a --paths edit/a deps", new(&["edit/a", "deps"])),
        ("--paths edit/a deps --branch=work-a --parent=main ../a", new(&["edit/a", "deps"])),
        ("../a --parent main --branch work-a --paths .", new(&["."])),
        ("../a --branch work-a --paths deps", Err("folder new needs --parent <branch>")),
        ("../a --parent main --paths deps", Err("folder new needs --branch <branch>")),
        ("../a --parent main --branch work-a", Err("folder new needs --paths <path>...")),
        ("--parent main --branch work-a --paths deps", Err("folder new needs <path>")),
        ("../a --parent main --branch work-a --paths", Err("--paths needs at least one path")),
        ("../a --parent main --branch work-a --paths deps --paths src", Err("--paths is given twice")),
        ("../a --branch work-a --paths deps --parent", Err("--parent needs a branch")),
        ("../a --parent --branch work-a --paths deps", Err("--parent needs a branch, not \"--branch\"")),
        ("../a --parent main --branch b --branch=c --paths deps", Err("--branch is given twice")),
        ("../a ../b --parent main --branch work-a --paths deps", Err("unexpected word \"../b\" in folder new")),
        (
            "../a --parent main --branch work-a --paths deps --with web",
            Err("unknown folder new argument \"--with\""),
        ),
        (
            "../a --with=web --parent main --branch work-a --paths deps",
            Err("unknown folder new argument \"--with=web\""),
        ),
    ];
    for (line, expected) in rows {
        let words: Vec<String> = line.split(' ').map(str::to_string).collect();
        assert_eq!(parse_new_args(&words), expected.map_err(str::to_string), "{line}");
    }
}
