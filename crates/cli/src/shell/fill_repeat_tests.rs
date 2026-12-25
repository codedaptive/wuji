// codechi:test zit
//! Pure tests of fill_repeat: THE_REPEAT in a next becomes the command line as run, quoted in plain and raw in JSON.

use super::fill_repeat;
use crate::report::{render_json, render_plain};
use verbs::report::{ExitCode, Report};

fn report(next: &str) -> Report {
    Report {
        verb: "save".to_string(),
        exit: ExitCode::Failure,
        outcome: "signing-failed".to_string(),
        lines: Vec::new(),
        owner: None,
        next: next.to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn fill_repeat_puts_the_command_line_as_run_in_the_next() {
    let rows: [(&str, &str, &[&str], &str, &str); 5] = [
        ("no mark", "run ccwuji status", &["save", "a b"], "next: run ccwuji status\n", "\"next\":\"run ccwuji status\""),
        (
            "a sentence with spaces",
            "fix it, then \u{FDD3}",
            &["save", "Save signing work"],
            "next: fix it, then ccwuji save 'Save signing work'\n",
            "\"next\":\"fix it, then ccwuji save Save signing work\"",
        ),
        (
            "subcommand, path with a space, actor",
            "then \u{FDD3}",
            &["folder", "release", "/tmp/a b", "--actor", "bob"],
            "next: then ccwuji folder release '/tmp/a b' --actor bob\n",
            "\"next\":\"then ccwuji folder release /tmp/a b --actor bob\"",
        ),
        (
            "--json kept as written",
            "then \u{FDD3}",
            &["--json", "join"],
            "next: then ccwuji --json join\n",
            "\"next\":\"then ccwuji --json join\"",
        ),
        (
            "a quote in a word",
            "then \u{FDD3}",
            &["save", "it's"],
            "next: then ccwuji save 'it'\\''s'\n",
            "\"next\":\"then ccwuji save it's\"",
        ),
    ];
    for (name, next, argv, plain, json) in rows {
        let argv: Vec<String> = argv.iter().map(|word| word.to_string()).collect();
        let filled = fill_repeat(report(next), &argv);
        if cfg!(not(windows)) {
            assert_eq!(render_plain(&filled), plain, "{name}");
        }
        assert!(render_json(&filled).contains(json), "{name}: {}", render_json(&filled));
    }
}
