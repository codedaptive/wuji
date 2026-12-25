// codechi:test zit
//! run_stats: --actor and --key are stats usage before anything is read, and so is a --since period it cannot read.
//! The context is built by hand, cwd does not exist, and no row reaches the savings record or git.

use std::path::Path;
use std::time::Duration;

use super::run_stats;
use crate::args::ParsedArgs;
use verbs::args::find_verb;
use verbs::report::ExitCode;
use crate::shell::ShellContext;

/// The row's name, --actor, --key, the other words, and the flag the usage reason names.
type Row = (&'static str, Option<&'static str>, Option<&'static str>, &'static [&'static str], &'static str);

#[test]
fn stats_refuses_log_filters_and_a_bad_period_before_reading() {
    let rows: [Row; 4] = [
        ("actor", Some("alice"), None, &[], "--actor"),
        ("key", None, Some("key-1"), &[], "--key"),
        ("both", Some("alice"), Some("key-1"), &["--since", "nope"], "--actor"),
        ("bad since", None, None, &["--since", "nope"], "--since"),
    ];
    let mut failures = Vec::new();
    for (name, actor, key, rest, flag) in rows {
        let context = ShellContext {
            args: ParsedArgs {
                verb: find_verb("stats").expect("stats is a verb"),
                rest: rest.iter().map(ToString::to_string).collect(),
                dash_dash: None,
                json: false,
                key: key.map(str::to_string),
                actor: actor.map(str::to_string),
            },
            actor: String::new(),
            folder: None,
            config: None,
            protected: Vec::new(),
            folders_wait: Duration::ZERO,
        };
        let report = run_stats(&context, Path::new("/nonexistent/wuji-run-stats-zut"));
        let result = std::panic::catch_unwind(|| {
            assert_eq!(report.verb, "stats", "{name}");
            assert_eq!(report.exit, ExitCode::Usage, "{name}");
            assert_eq!(report.outcome, "usage", "{name}");
            assert!(report.lines[0].contains(flag), "{name}: {:?}", report.lines);
            assert_eq!(report.next, "ccwuji stats [--zone <zone>] [--since <when>] [--json]", "{name}");
            assert!(report.fields.is_empty(), "{name}");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
