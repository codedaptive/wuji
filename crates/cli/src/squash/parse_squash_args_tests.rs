// codechi:test rit
use std::collections::BTreeMap;

use wuji_types::SquashPart;

use super::{parse_squash_args, SquashArgs};
use verbs::config::{Config, ZoneConfig};

fn config() -> Config {
    Config {
        origin_branch: Some("main".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::from([
            ("a".to_string(), ZoneConfig { paths: vec!["src/a".to_string()] }),
            ("b".to_string(), ZoneConfig { paths: vec!["src/b".to_string()] }),
        ]),
        root_files: Vec::new(),
        build_dirs: Vec::new(),
        cap_bytes: 1,
        floor_bytes: 0,
        formatter: None,
        evidence: None,
        hotfix: None,
        save_refuse: None,
        receipts: None,
        moot: None,
        join_wait_seconds: None,
        checkpoint_remote: None,
        merge: Default::default(),
    }
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| word.to_string()).collect()
}

#[test]
fn parse_squash_args_reads_each_line_or_refuses_it() {
    use SquashPart::{Fix, Without};

    for (line, zone, message, part) in [
        (&["b"][..], "b", None, None),
        (&["b", "--message", "Subject\n\nBody."], "b", Some("Subject\n\nBody."), None),
        (&["--message", " leading space kept ", "a"], "a", Some(" leading space kept "), None),
        (&["a", "--message=x: y"], "a", Some("x: y"), None),
        (&["--message=--json", "b"], "b", Some("--json"), None),
        (&["a", "--fix", "r"], "a", None, Some(Fix { request: "r".into() })),
        (&["--fix", "r", "--message", "subject", "a"], "a", Some("subject"), Some(Fix { request: "r".into() })),
        (&["a", "--message", "subject", "--fix", "r"], "a", Some("subject"), Some(Fix { request: "r".into() })),
        (&["a", "--fix=r"], "a", None, Some(Fix { request: "r".into() })),
        (&["a", "--without", "r"], "a", None, Some(Without { requests: vec!["r".into()] })),
        (&["a", "--without", "r1", "--without", "r2", "--without", "r3"], "a", None,
            Some(Without { requests: vec!["r1".into(), "r2".into(), "r3".into()] })),
        (&["--without=r", "a"], "a", None, Some(Without { requests: vec!["r".into()] })),
        (&["--without", "r", "--message", "subject", "a"], "a", Some("subject"),
            Some(Without { requests: vec!["r".into()] })),
        (&["a", "--message", "subject", "--without", "r"], "a", Some("subject"),
            Some(Without { requests: vec!["r".into()] })),
        (&["a", "--fix", "--without"], "a", None, Some(Fix { request: "--without".into() })),
        (&["a", "--without", "--fix"], "a", None, Some(Without { requests: vec!["--fix".into()] })),
        (&["a", "--fix", "  r  "], "a", None, Some(Fix { request: "  r  ".into() })),
    ] {
        let message = message.map(str::to_string);
        let expected = Ok(SquashArgs { zone: zone.to_string(), message, part, only: None });
        assert_eq!(parse_squash_args(&words(line), &config()), expected, "{line:?}");
    }

    for (line, message) in [
        (&["a", "--only", "r1"][..], None),
        (&["--only=r1", "a"], None),
        (&["a", "--only", "r1", "--message", "subject"], Some("subject")),
        (&["--message=subject", "--only", "r1", "a"], Some("subject")),
    ] {
        let expected = Ok(SquashArgs {
            zone: "a".to_string(),
            message: message.map(str::to_string),
            part: None,
            only: Some("r1".to_string()),
        });
        assert_eq!(parse_squash_args(&words(line), &config()), expected, "{line:?}");
    }

    for (line, reason) in [
        (&[][..], "squash needs a zone"),
        (&["a", "b"], "unexpected word \"b\" after the zone"),
        (&["--force"], "unknown zone \"--force\": the config names a, b"),
        (&["a", "--message"], "--message needs a text"),
        (&["--message", "", "a"], "--message needs a text that is not empty or only whitespace"),
        (&["a", "--message="], "--message needs a text that is not empty or only whitespace"),
        (&["a", "--message", " \n\t"], "--message needs a text that is not empty or only whitespace"),
        (&["a", "--message", "one", "--message=two"], "--message is given twice"),
        (&["--message", "text"], "squash needs a zone"),
        (&["a", "b", "--message"], "unexpected word \"b\" after the zone"),
        (&["a", "--fix"], "--fix needs a request name"),
        (&["a", "--fix="], "--fix needs a request name"),
        (&["a", "--fix= \t"], "--fix needs a request name"),
        (&["a", "--fix", ""], "--fix needs a request name"),
        (&["a", "--fix", " \t"], "--fix needs a request name"),
        (&["a", "--without"], "--without needs a request name"),
        (&["a", "--without="], "--without needs a request name"),
        (&["a", "--without= \t"], "--without needs a request name"),
        (&["a", "--without", ""], "--without needs a request name"),
        (&["a", "--without", " \t"], "--without needs a request name"),
        (&["a", "--fix", "r", "--fix=s"], "--fix is given twice"),
        (&["a", "--without", "r", "--fix", "s"], "--fix and --without are given together"),
        (&["a", "--fix", "r", "--without", "s"], "--fix and --without are given together"),
        (&["a", "b", "--fix"], "unexpected word \"b\" after the zone"),
        (&["a", "--fix=r", "--fix=s", "b"], "--fix is given twice"),
        (&["a", "--only", "r1", "--fix", "r1"], "--only and --fix are given together"),
        (&["a", "--fix", "r1", "--only", "r1"], "--only and --fix are given together"),
        (&["a", "--only", "r1", "--without", "r1"], "--only and --without are given together"),
        (&["a", "--without=r1", "--only=r1"], "--only and --without are given together"),
        (&["a", "--only", "r1", "--only", "r1"], "--only is given twice"),
        (&["a", "--only=r1", "--only=r2"], "--only is given twice"),
        (&["a", "--only"], "--only needs a request name"),
        (&["a", "--only="], "--only needs a request name"),
        (&["a", "--only", ""], "--only needs a request name"),
        (&["a", "--only", " \t"], "--only needs a request name"),
    ] {
        assert_eq!(parse_squash_args(&words(line), &config()), Err(reason.to_string()), "{line:?}");
    }
}
