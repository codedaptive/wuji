// codechi:test zit

use verbs::report::{next_word, ExitCode, OutValue, Report};
use verbs::savings::Savings;

use super::render_plain;

fn report(lines: &[&str], owner: Option<&str>, next: &str) -> Report {
    Report {
        verb: "init".to_string(),
        exit: ExitCode::Done,
        outcome: "written".to_string(),
        lines: lines.iter().map(|l| l.to_string()).collect(),
        owner: owner.map(str::to_string),
        next: next.to_string(),
        fields: vec![("config_path".to_string(), OutValue::Text("/r/.git/wuji/config.json".to_string()))],
    }
}

#[test]
fn lines_then_next_and_no_fields() {
    assert_eq!(
        render_plain(&report(&["wrote /c.json", "zones: a"], None, "ccwuji folder zone a p")),
        "wrote /c.json\nzones: a\nnext: ccwuji folder zone a p\n"
    );
}

#[test]
fn a_refusal_shows_its_owner_before_next() {
    let mut refused = report(&["config differs in: remote"], Some("the existing config at /c.json"), "ccwuji init");
    refused.exit = ExitCode::Refused;
    refused.outcome = "refused".to_string();
    assert_eq!(
        render_plain(&refused),
        "config differs in: remote\nowner: the existing config at /c.json\nnext: ccwuji init\n"
    );
}

#[test]
fn no_lines_is_only_the_next_line() {
    assert_eq!(render_plain(&report(&[], None, "repeat the same command")), "next: repeat the same command\n");
}

#[test]
fn empty_next_is_omitted_only_for_checkout_status() {
    for (verb, outcome, expected) in [
        ("status", "checkout", "branch: work\nparent: main\n"),
        ("init", "written", "branch: work\nparent: main\nnext: \n"),
    ] {
        let mut value = report(&["branch: work", "parent: main"], None, "");
        value.verb = verb.into();
        value.outcome = outcome.into();
        assert_eq!(render_plain(&value), expected, "{verb} {outcome}");
    }
}

#[test]
fn the_last_line_is_always_next() {
    for owner in [None, Some("pid 7 on h")] {
        let text = render_plain(&report(&["a", "b"], owner, "do it"));
        assert_eq!(text.lines().last(), Some("next: do it"));
    }
}

#[test]
fn a_marked_next_word_prints_as_one_shell_word() {
    let next = format!("git restore --staged -- {} src/file", next_word("src/a b"));
    assert_eq!(render_plain(&report(&[], None, &next)), "next: git restore --staged -- 'src/a b' src/file\n");
    assert_eq!(
        render_plain(&report(&["one", "skipped; next: cd \u{FDD0}/w/a b\u{FDD1}, then repeat"], None, "ccwuji init")),
        "one\nskipped; next: cd '/w/a b', then repeat\nnext: ccwuji init\n"
    );
    let next = format!("cd {}", next_word("/w/a\u{FDD0}b\u{FDD1}c\u{FDD2}d"));
    assert_eq!(render_plain(&report(&[], None, &next)), "next: cd '/w/a\u{FDD0}b\u{FDD1}c\u{FDD2}d'\n");
}

fn with_saved(mut report: Report) -> Report {
    let savings = Savings { baseline: "git status --short over this folder".to_string(), baseline_chars: 400 };
    report.fields.push(("savings".to_string(), OutValue::Saved(savings)));
    report
}

#[test]
fn savings_open_with_their_line_then_the_unchanged_body() {
    // Body "a\nnext: do it\n" is 2 + 12 = 14 chars: X = 4; 400 chars: B = 100; N = 96, 96%.
    assert_eq!(
        render_plain(&with_saved(report(&["a"], None, "do it"))),
        "[ccwuji] tokens saved ≈ 96 (96%), estimate\n\na\nnext: do it\n"
    );
}

#[test]
fn the_output_is_counted_in_characters_not_bytes() {
    // Body "ééééé\nnext: do it\n" is 6 + 12 = 18 chars (23 bytes): X = 5 (bytes would give 6); 400 chars: B = 100;
    // N = 95, 95% (bytes would give 94, 94%).
    let text = render_plain(&with_saved(report(&["ééééé"], None, "do it")));
    assert!(text.starts_with("[ccwuji] tokens saved ≈ 95 (95%), estimate\n"), "{text}");
    assert!(text.ends_with("\n\nééééé\nnext: do it\n"), "{text}");
}
