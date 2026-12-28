// codechi:test zut
use super::{
    find_help_entry, help_report, landing_help_lines, operator_help_lines, HelpRequest, HelpTopic, HELP_GROUPS,
};
use crate::report::{render_json, render_plain};
use verbs::report::{ExitCode, OutValue};

fn verb(name: &str, json: bool) -> HelpRequest {
    HelpRequest { json, topic: HelpTopic::Verb(find_help_entry(name).expect("the verb is in the help")) }
}

#[test]
fn the_program_help_is_done_and_next_is_status() {
    let report = help_report(&HelpRequest { json: false, topic: HelpTopic::Program });
    assert_eq!(report.verb, "help");
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "help");
    assert_eq!(report.next, "ccwuji status");
    assert_eq!(report.lines[0], "ccwuji <verb> [args] [--json] [--key <operation key>] [--actor <name>]");
    assert!(render_plain(&report).ends_with("next: ccwuji status\n"));
}

#[test]
fn the_program_help_lists_every_verb_in_its_json() {
    let report = help_report(&HelpRequest { json: true, topic: HelpTopic::Program });
    let [(key, OutValue::Raw(verbs))] = report.fields.as_slice() else {
        panic!("one Raw field: {:?}", report.fields);
    };
    assert_eq!(key, "verbs");
    assert_eq!(verbs.len(), 46);
    let actual: Vec<_> = verbs
        .iter()
        .map(|verb| {
            let (name, rest) = verb
                .strip_prefix(r#"{"name":""#)
                .and_then(|entry| entry.split_once(r#"","group":""#))
                .unwrap_or_else(|| panic!("bad verb entry: {verb}"));
            let (group, _) = rest.split_once(r#"",""#).unwrap_or_else(|| panic!("bad verb entry: {verb}"));
            (name, group)
        })
        .collect();
    let expected: Vec<_> = HELP_GROUPS
        .iter()
        .flat_map(|group| group.entries.iter().map(move |entry| (entry.name, group.key)))
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn a_verb_help_is_done_and_next_is_status() {
    let report = help_report(&verb("status", false));
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "help");
    assert_eq!(report.next, "ccwuji status");
    assert_eq!(
        render_plain(&report),
        "ccwuji status [--json]\nwhere you are: your branch, its parent, what you changed, whether the parent moved, \
         anything conflicted, and the next step\ntokens saved is counted against: git status and git diff HEAD over this folder\nnext: ccwuji status\n"
    );
}

#[test]
fn a_verb_help_as_json_is_one_object_with_its_entry() {
    assert_eq!(
        render_json(&help_report(&verb("undo", true))),
        concat!(
            r#"{"verb":"help","ok":true,"outcome":"help","exit":0,"next":"ccwuji status","#,
            r#""lines":["ccwuji undo [--key <key>] [--json]","take back your own last step"],"owner":null,"#,
            r#""verbs":[{"name":"undo","group":"agent","line":"take back your own last step","#,
            r#""usage":["ccwuji undo [--key <key>] [--json]"]}]}"#,
            "\n"
        )
    );
    let report = help_report(&verb("folder", true));
    let [(key, OutValue::Raw(entries))] = report.fields.as_slice() else {
        panic!("one Raw field: {:?}", report.fields);
    };
    assert_eq!(key, "verbs");
    let groups: Vec<String> = entries.iter().map(|entry| {
        serde_json::from_str::<serde_json::Value>(entry).unwrap()["group"].as_str().unwrap().to_string()
    }).collect();
    assert_eq!(groups, ["folder", "folder", "landing"]);
}

#[test]
fn the_operators_flow_is_done_and_next_is_init() {
    let report = help_report(&HelpRequest { json: true, topic: HelpTopic::Operator });
    assert_eq!(report.verb, "help");
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "help");
    assert_eq!(report.next, "ccwuji init");
    assert_eq!(report.lines, operator_help_lines());
    assert_eq!(report.fields, vec![("topic".to_string(), OutValue::Text("operator".to_string()))]);
}

#[test]
fn the_landing_flow_is_done_and_next_is_init() {
    let report = help_report(&HelpRequest { json: true, topic: HelpTopic::Landing });
    assert_eq!(report.verb, "help");
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "help");
    assert_eq!(report.next, "ccwuji init");
    assert_eq!(report.lines, landing_help_lines());
    assert_eq!(report.fields, vec![("topic".to_string(), OutValue::Text("landing".to_string()))]);
}

#[test]
fn an_unknown_verb_is_helps_usage_error() {
    let report = help_report(&HelpRequest { json: false, topic: HelpTopic::Unknown("nosuch".to_string()) });
    assert_eq!(report.verb, "help");
    assert_eq!(report.exit, ExitCode::Usage);
    assert_eq!(report.lines[0], r#"unknown verb "nosuch""#);
    assert!(report.lines[1].starts_with("verbs: "), "{}", report.lines[1]);
    assert_eq!(report.next, "ccwuji help [<verb>] [--json]");
}

#[test]
fn more_than_one_verb_is_helps_usage_error() {
    let report = help_report(&HelpRequest { json: false, topic: HelpTopic::TooMany });
    assert_eq!(report.exit, ExitCode::Usage);
    assert_eq!(report.lines[0], "help takes at most one verb");
    assert_eq!(report.next, "ccwuji help [<verb>] [--json]");
}
