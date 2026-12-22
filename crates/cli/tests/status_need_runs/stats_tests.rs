// codechi:test rit
use crate::{json::{self, Value}, observe::peer, support::*};
use std::{fs, io::Write};

fn field<'a>(object: &'a [(String, Value)], key: &str) -> &'a Value {
    &object.iter().find(|(name, _)| name == key).unwrap().1
}

fn counts(object: &[(String, Value)], requests: u64, needs: u64, gaps: u64, needed: u64) {
    for (key, value) in [("requests", requests), ("needs", needs), ("gaps", gaps), ("requests_that_needed", needed)] {
        assert_eq!(field(object, key), &Value::Number(value), "{key}");
    }
}

#[test]
fn stats_counts_real_needs_filters_and_reports_unreadable_without_writes() {
    let f = Fixture::new(); let other = peer(&f, "other", &["src".into()]);
    for (folder, path) in [(&other, "sub"), (&f.request, "sub"), (&f.request, "src")] {
        json::check(f.command(folder, &["--json", "need", path]).output().unwrap(), "need", 0, "needed");
    }
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]); let log = f.log();
    for args in [vec!["--json", "stats"], vec!["--json", "stats", "--zone", "core"]] {
        let report = json::read(f.app(&args), "stats", 0);
        let zones = report.items("zones"); assert_eq!(zones.len(), 1);
        let Value::Object(zone) = &zones[0] else { panic!("{zones:?}") };
        assert_eq!(field(zone, "zone"), &Value::Text("core".into())); counts(zone, 2, 3, 1, 2);
        counts(report.object("total"), 2, 3, 1, 2); assert_eq!(report.number("unreadable"), 0);
        assert_eq!(report.items("top_paths"), &[
            Value::Object(vec![("path".into(), Value::Text("sub".into())), ("count".into(), Value::Number(2))]),
            Value::Object(vec![("path".into(), Value::Text("src".into())), ("count".into(), Value::Number(1))]),
        ]);
    }
    let plain = f.app(&["stats"]); assert_eq!(plain.status.code(), Some(0));
    let text = String::from_utf8(plain.stdout).unwrap();
    let expected = [
        "core: requests 2, needs 3, gaps 1, requests that needed paths 2",
        "total: requests 2, needs 3, gaps 1, requests that needed paths 2",
        "2 sub",
        "1 src",
    ];
    assert!(text.lines().collect::<Vec<_>>().windows(4).any(|run| run == expected), "{text}");
    assert!(!text.contains("unreadable need lines"));
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs); assert_eq!(f.log(), log);
    let unknown = json::read(f.app(&["--json", "stats", "--zone", "not-a-zone"]), "stats", 3);
    assert_eq!(unknown.text("outcome"), "refused");
    fs::OpenOptions::new().append(true).open(f.common.join("wuji/needs.jsonl")).unwrap().write_all(b"garbage\n").unwrap();
    let plain = f.app(&["stats"]); assert_eq!(plain.status.code(), Some(0));
    let text = String::from_utf8(plain.stdout).unwrap();
    // The unreadable line ends the needs report: the tokens-saved section's heading comes right after it.
    let lines: Vec<_> = text.lines().collect();
    let at = lines.iter().position(|line| *line == "unreadable need lines: 1").expect(&text);
    assert!(lines[at + 1].starts_with("tokens saved since "), "{text}");
    let report = json::read(f.app(&["--json", "stats"]), "stats", 0); assert_eq!(report.number("unreadable"), 1);
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs); assert_eq!(f.log(), log);
}

const ESTIMATES: &str = "estimates: each answer and the git output it replaces, counted at four characters to a token; an upper bound, as if all of that output would have been read";

fn savings_line(time: &str, repo: &str, output: u64, baseline: u64) -> String {
    format!(r#"{{"time":"{time}",{repo}"folder":"/f","verb":"status","output_tokens":{output},"baseline_tokens":{baseline},"session":null}}"#)
}

fn row(repo: Value, calls: u64, output: u64, baseline: u64, saved: u64, percent: u64) -> Value {
    let mut members = vec![("repo".to_string(), repo)];
    for (key, value) in [("calls", calls), ("output_tokens", output), ("baseline_tokens", baseline), ("saved_tokens", saved), ("percent", percent)] {
        members.push((key.to_string(), Value::Number(value)));
    }
    Value::Object(members)
}

/// The section's lines after its heading, from plain stdout: everything between the heading and `next:`.
fn section_after_heading(stdout: &[u8], heading: &str) -> Vec<String> {
    let text = String::from_utf8(stdout.to_vec()).unwrap();
    let lines: Vec<_> = text.lines().collect();
    let at = lines.iter().position(|line| line.starts_with(heading)).unwrap_or_else(|| panic!("{heading}: {text}"));
    lines[at + 1..].iter().take_while(|line| !line.starts_with("next:")).map(ToString::to_string).collect()
}

#[test]
fn stats_sums_tokens_saved_from_the_users_record() {
    let f = Fixture::new();
    let (now, past) = ("2999-01-01T00:00:00Z", "2000-01-01T00:00:00Z");
    let record = [
        savings_line(now, r#""repo":"alpha","#, 10, 100), savings_line(now, r#""repo":"alpha","#, 50, 40),
        savings_line(now, r#""repo":"beta","#, 5, 200), savings_line(now, r#""repo":null,"#, 1, 11),
        savings_line(now, "", 0, 5), savings_line(past, r#""repo":"alpha","#, 0, 1000), "garbage".to_string(),
    ].join("\n") + "\n";
    write(&f.root, ".local/state/ccwuji/savings.jsonl", record.as_bytes());
    let recent = [
        "beta: 1 answers, saved ≈ 195 tokens of 200 (97%)", "alpha: 2 answers, saved ≈ 90 tokens of 140 (64%)",
        "(repository not recorded): 2 answers, saved ≈ 15 tokens of 16 (93%)", "total: 5 answers, saved ≈ 300 tokens of 356 (84%)",
        ESTIMATES, "unreadable savings lines: 1",
    ];
    let all = [
        "alpha: 3 answers, saved ≈ 1090 tokens of 1140 (95%)", "beta: 1 answers, saved ≈ 195 tokens of 200 (97%)",
        "(repository not recorded): 2 answers, saved ≈ 15 tokens of 16 (93%)", "total: 6 answers, saved ≈ 1300 tokens of 1356 (95%)",
        ESTIMATES, "unreadable savings lines: 1",
    ];
    let periods: [(&[&str], &str, &[&str]); 5] = [
        (&[], "tokens saved since ", &recent),
        (&["--since", "1h"], "tokens saved since ", &recent),
        (&["--since=2d"], "tokens saved since ", &recent),
        (&["--since", "2001-01-01"], "tokens saved since 2001-01-01T00:00:00Z (estimates)", &recent),
        (&["--since", "1999-12-31"], "tokens saved since 1999-12-31T00:00:00Z (estimates)", &all),
    ];
    for (words, heading, expected) in periods {
        let plain = f.app(&[&["stats"], words].concat()); assert_eq!(plain.status.code(), Some(0), "{words:?}");
        assert_eq!(section_after_heading(&plain.stdout, heading), expected, "{words:?}");
    }
    let report = json::read(f.app(&["--json", "stats", "--since", "2001-01-01"]), "stats", 0);
    assert_eq!(report.number("unreadable"), 0);
    let saved = report.object("tokens_saved");
    assert_eq!(field(saved, "since"), &Value::Text("2001-01-01T00:00:00Z".into()));
    assert_eq!(field(saved, "estimate"), &Value::Bool(true));
    assert_eq!(field(saved, "counted"), &Value::Text(ESTIMATES["estimates: ".len()..].into()));
    assert_eq!(field(saved, "repositories"), &Value::Items(vec![
        row(Value::Text("beta".into()), 1, 5, 200, 195, 97), row(Value::Text("alpha".into()), 2, 60, 140, 90, 64),
        row(Value::Null, 2, 1, 16, 15, 93),
    ]));
    let Value::Object(total) = field(saved, "total") else { panic!("{saved:?}") };
    let Value::Object(expected_total) = row(Value::Null, 5, 66, 356, 300, 84) else { unreachable!() };
    assert_eq!(total, &expected_total[1..]);
    assert_eq!(field(saved, "unreadable"), &Value::Number(1));
    json::check(f.app(&["--json", "stats", "--since", "nope"]), "stats", 2, "usage");
    // Outside a repository: GIT_CEILING_DIRECTORIES stops git looking above the empty folder.
    let outside = f.tmp.0.join("outside"); fs::create_dir(&outside).unwrap();
    let run = |args: &[&str]| f.command(&outside, args).env("GIT_CEILING_DIRECTORIES", &f.tmp.0).output().unwrap();
    let plain = run(&["stats", "--since", "2001-01-01"]); assert_eq!(plain.status.code(), Some(0), "{plain:?}");
    let text = String::from_utf8(plain.stdout).unwrap();
    let heading = "tokens saved since 2001-01-01T00:00:00Z (estimates)";
    assert_eq!(text.lines().next(), Some(heading), "{text}");
    assert_eq!(section_after_heading(text.as_bytes(), heading), recent, "{text}");
    let output = run(&["--json", "stats"]);
    assert!(!String::from_utf8_lossy(&output.stdout).contains("\"zones\""), "{output:?}");
    let report = json::read(output, "stats", 0);
    assert_eq!(field(report.object("tokens_saved"), "unreadable"), &Value::Number(1));
    json::check(run(&["--json", "stats", "--zone", "core"]), "stats", 2, "usage");
}
