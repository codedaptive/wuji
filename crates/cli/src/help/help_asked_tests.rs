// codechi:test zit
use super::{help_asked, HelpTopic};

fn asked(words: &[&str]) -> Option<(bool, String)> {
    let argv = words.iter().map(|word| (*word).to_string()).collect::<Vec<_>>();
    help_asked(&argv).map(|request| {
        let topic = match request.topic {
            HelpTopic::Program => "program".to_string(),
            HelpTopic::Operator => "operator".to_string(),
            HelpTopic::Landing => "landing".to_string(),
            HelpTopic::Verb(group, entry) => format!("verb {} {}", group.key, entry.name),
            HelpTopic::Unknown(word) => format!("unknown {word}"),
            HelpTopic::TooMany => "too-many".to_string(),
        };
        (request.json, topic)
    })
}

fn yes(json: bool, topic: &str) -> Option<(bool, String)> {
    Some((json, topic.to_string()))
}

#[test]
fn help_alone_is_the_program_help() {
    assert_eq!(asked(&["help"]), yes(false, "program"));
}

#[test]
fn the_help_flags_alone_are_the_program_help() {
    assert_eq!(asked(&["--help"]), yes(false, "program"));
    assert_eq!(asked(&["-h"]), yes(false, "program"));
    assert_eq!(asked(&["--json", "-h"]), yes(true, "program"));
}

#[test]
fn every_form_of_one_verb_asks_for_its_help() {
    for words in [
        &["help", "save"][..],
        &["save", "--help"],
        &["save", "-h"],
        &["--help", "save"],
        &["save", "x", "--actor", "a", "-h"],
    ] {
        assert_eq!(asked(words), yes(false, "verb agent save"), "{words:?}");
    }
}

#[test]
fn version_has_a_help() {
    assert_eq!(asked(&["help", "--version"]), yes(false, "verb setup --version"));
    assert_eq!(asked(&["--version", "--help"]), yes(false, "verb setup --version"));
}

#[test]
fn help_has_a_help() {
    for (words, json) in [
        (&["help", "help"][..], false),
        (&["help", "--help"], false),
        (&["help", "-h"], false),
        (&["--help", "help"], false),
        (&["--json", "help", "-h"], true),
    ] {
        assert_eq!(asked(words), yes(json, "verb setup help"), "{words:?}");
    }
}

#[test]
fn help_operator_is_the_operators_flow() {
    assert_eq!(asked(&["help", "operator"]), yes(false, "operator"));
    assert_eq!(asked(&["--json", "help", "operator"]), yes(true, "operator"));
}

#[test]
fn help_landing_is_the_landing_flow() {
    assert_eq!(asked(&["help", "landing"]), yes(false, "landing"));
    assert_eq!(asked(&["--json", "help", "landing"]), yes(true, "landing"));
}

#[test]
fn help_of_an_unknown_verb_is_unknown() {
    assert_eq!(asked(&["help", "nosuch"]), yes(false, "unknown nosuch"));
    assert_eq!(asked(&["help", "help operator"]), yes(false, "unknown help operator"));
    assert_eq!(asked(&["help", "help landing"]), yes(false, "unknown help landing"));
}

#[test]
fn help_with_two_verbs_is_too_many() {
    assert_eq!(asked(&["help", "save", "join"]), yes(false, "too-many"));
}

#[test]
fn lines_that_do_not_ask_for_help_are_none() {
    for words in [
        &["nosuch", "--help"][..],
        &["help operator", "--help"],
        &["save"],
        &["bisect", "a", "b", "--timeout", "5", "--", "cmd", "--help"],
        &["--", "help"],
        &[],
    ] {
        assert_eq!(asked(words), None, "{words:?}");
    }
}

#[test]
fn help_wins_over_a_global_flag_error() {
    assert_eq!(asked(&["--json", "--json", "help"]), yes(true, "program"));
}
