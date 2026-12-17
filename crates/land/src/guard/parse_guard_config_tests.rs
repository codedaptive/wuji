// codechi:test zit
//! parse_guard_config: text that is not an object refused; a config with and without its optional chain read back;
//! a chain that is not a string and an unknown key refused. It runs oplog's parse_json_string, which is pure code.
//! tests/land_rit/guard_codec.rs runs the other refusals through read_guard_config.

use super::parse_guard_config::parse_guard_config;
use crate::LandRefs;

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
        let (actual_refs, actual_chain) = parse_guard_config(text).unwrap();
        assert_eq!(actual_refs, refs(), "{text}");
        assert_eq!(actual_chain.as_deref(), chain, "{text}");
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
