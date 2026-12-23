// codechi:test zut

use super::{parse_zone_set_args, ZoneSetArgs};

enum Expected {
    Ok(ZoneSetArgs),
    Err,
    BothRootFlags,
}

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_string()).collect()
}

#[test]
fn parse_zone_set_args_cases() {
    let rows = [
        ("paths keep order", &["set", "core=a,b"][..], Expected::Ok(ZoneSetArgs {
            zone: "core".into(), paths: vec!["a".into(), "b".into()], root_files: None, add: false,
        })),
        ("empty paths", &["set", "core="][..], Expected::Ok(ZoneSetArgs {
            zone: "core".into(), paths: Vec::new(), root_files: None, add: false,
        })),
        ("whole tree", &["set", "core=."][..], Expected::Ok(ZoneSetArgs {
            zone: "core".into(), paths: vec![".".into()], root_files: None, add: false,
        })),
        ("root files keep order", &["set", "core=src", "--root-file", "one", "--root-file", "two"][..], Expected::Ok(ZoneSetArgs {
            zone: "core".into(), paths: vec!["src".into()], root_files: Some(vec!["one".into(), "two".into()]), add: false,
        })),
        ("root files none", &["set", "core=src", "--root-files-none"][..], Expected::Ok(ZoneSetArgs {
            zone: "core".into(), paths: vec!["src".into()], root_files: Some(Vec::new()), add: false,
        })),
        ("no root flag", &["set", "core=src"][..], Expected::Ok(ZoneSetArgs {
            zone: "core".into(), paths: vec!["src".into()], root_files: None, add: false,
        })),
        ("add", &["set", "core=src", "--add"][..], Expected::Ok(ZoneSetArgs {
            zone: "core".into(), paths: vec!["src".into()], root_files: None, add: true,
        })),
        ("empty path among others", &["set", "core=a,,b"][..], Expected::Err),
        ("no equals sign", &["set", "core"][..], Expected::Err),
        ("empty zone name", &["set", "=src"][..], Expected::Err),
        ("both root flags", &["set", "core=src", "--root-file", "one", "--root-files-none"][..], Expected::BothRootFlags),
        ("second value word", &["set", "core=src", "other=lib"][..], Expected::Err),
        ("unknown flag", &["set", "core=src", "--flag"][..], Expected::Err),
        ("add twice", &["set", "core=src", "--add", "--add"][..], Expected::Err),
        ("missing zone word", &["set"][..], Expected::Err),
        ("missing sub-verb", &[][..], Expected::Err),
        ("wrong sub-verb", &["show", "core=src"][..], Expected::Err),
    ];
    for (name, input, expected) in rows {
        let result = parse_zone_set_args(&words(input));
        match expected {
            Expected::Ok(expected) => assert_eq!(result, Ok(expected), "{name}"),
            Expected::Err => assert!(result.is_err(), "{name}: {result:?}"),
            Expected::BothRootFlags => {
                let error = result.expect_err(name);
                assert!(error.contains("--root-file"), "{name}: {error}");
                assert!(error.contains("--root-files-none"), "{name}: {error}");
            }
        }
    }
}
