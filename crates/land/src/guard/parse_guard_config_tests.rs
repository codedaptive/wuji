// codechi:test zut
use super::parse_guard_config::parse_guard_config;
use wuji_types::LandRefs;

fn refused(text: &str) -> String {
    match parse_guard_config(text) {
        Ok(file) => panic!("{text:?} was accepted as {file:?}"),
        Err(why) => why,
    }
}

fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

#[test]
fn text_that_is_not_an_object_is_refused() {
    for text in ["", "\n", "[]", "\"main\"", "null", "origin_branch=main"] {
        refused(text);
    }
}

#[test]
fn a_config_is_read_with_or_without_its_chain() {
    for (text, chain) in [
        ("{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n", None),
        (
            "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\
             \"chain\":\"repo-hooks\"}\n",
            Some("repo-hooks"),
        ),
        (
            "{ \"chain\" : \"/abs/hooks\", \"remote\":\"origin\",\"origin_branch\":\"main\",\
             \"integration_branch\":\"integration\" }",
            Some("/abs/hooks"),
        ),
    ] {
        let file = parse_guard_config(text).unwrap();
        assert_eq!(file.refs, refs(), "{text}");
        assert_eq!(file.chain.as_deref(), chain, "{text}");
    }
}

#[test]
fn a_chain_that_is_not_a_string_or_an_unknown_key_is_refused() {
    for (text, why) in [
        (
            "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\"chain\":1}",
            "the value of \"chain\" is not a string",
        ),
        (
            "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\
             \"chains\":\"repo-hooks\"}",
            "unknown key \"chains\"",
        ),
    ] {
        let refusal = refused(text);
        assert!(refusal.starts_with(why), "{text}: {refusal}");
    }
}

#[test]
fn protected_names() {
    let prefix = r#"{"origin_branch":"main","integration_branch":"integration","remote":"origin""#;
    for (member, expected) in [
        ("", vec![]),
        (r#", "protected": []"#, vec![]),
        (r#", "protected": [ "candidate", "main" ]"#, vec!["candidate", "main"]),
    ] {
        let text = format!("{prefix}{member}}}");
        assert_eq!(parse_guard_config(&text).unwrap().protected, expected, "{text}");
    }
    for member in [
        r#""protected":"main""#,
        r#""protected":["main",1]"#,
        r#""protected":["main","main"]"#,
        r#""protected":["main",]"#,
        r#""protected":["main""#,
        r#""protected":[],"protected":[]"#,
    ] {
        let text = format!("{prefix},{member}}}");
        assert!(!refused(&text).is_empty(), "{text}");
    }
}
