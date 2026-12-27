// codechi:test zut

use super::{parse_add_release_args, AddReleaseWords};
use land::{LineVersion, ReleaseAsk};

fn parse(words: &[&str]) -> Result<AddReleaseWords, String> {
    parse_add_release_args(&words.iter().map(ToString::to_string).collect::<Vec<_>>())
}

fn asked(ask: ReleaseAsk) -> Result<AddReleaseWords, String> {
    Ok(AddReleaseWords { ask, from: None, role_froms: Vec::new(), policy_at: None, dry_run: false })
}

fn refused(reason: &str) -> Result<AddReleaseWords, String> {
    Err(reason.to_string())
}

const ONE_OF: &str = "give one of --feature, --major and --version";

#[test]
fn parse_add_release_args_reads_or_refuses_each_word() {
    let full = Ok(AddReleaseWords {
        ask: ReleaseAsk::Version(LineVersion { major: 1, minor: 3 }),
        from: Some("main~2".to_string()),
        role_froms: vec![
            ("develop".to_string(), "abc123".to_string()),
            ("candidate".to_string(), "v1.3.0".to_string()),
        ],
        policy_at: Some("def456".to_string()),
        dry_run: true,
    });
    let rows: Vec<(Vec<&str>, Result<AddReleaseWords, String>)> = vec![
        (vec!["--feature"], asked(ReleaseAsk::Feature)),
        (vec!["--major"], asked(ReleaseAsk::Major)),
        (vec!["--version", "3.2"], asked(ReleaseAsk::Version(LineVersion { major: 3, minor: 2 }))),
        (vec!["--version", "0.10"], asked(ReleaseAsk::Version(LineVersion { major: 0, minor: 10 }))),
        (
            vec![
                "--dry-run", "--from", "develop=abc123", "--policy-at", "def456", "--version", "1.3", "--from",
                "main~2", "--from", "candidate=v1.3.0",
            ],
            full,
        ),
        (vec![], refused("add-release needs one of --feature, --major and --version")),
        (vec!["--dry-run"], refused("add-release needs one of --feature, --major and --version")),
        (vec!["--feature", "--major"], refused(&format!("--feature and --major are both given; {ONE_OF}"))),
        (vec!["--major", "--version", "1.2"], refused(&format!("--major and --version are both given; {ONE_OF}"))),
        (vec!["--version", "1.2", "--feature"], refused(&format!("--version and --feature are both given; {ONE_OF}"))),
        (vec!["--feature", "--feature"], refused("--feature is given twice")),
        (vec!["--version", "1.2", "--version", "1.3"], refused("--version is given twice")),
        (vec!["--version"], refused("--version needs a version <X.Y>")),
        (vec!["--version", "--dry-run"], refused("--version needs a version <X.Y>")),
        (vec!["--version", "1"], refused("\"1\" is not a version <X.Y>: two whole numbers joined by a dot")),
        (vec!["--version", "1.2.3"], refused("\"1.2.3\" is not a version <X.Y>: two whole numbers joined by a dot")),
        (vec!["--version", "+1.2"], refused("\"+1.2\" is not a version <X.Y>: two whole numbers joined by a dot")),
        (vec!["--version", "1.-2"], refused("\"1.-2\" is not a version <X.Y>: two whole numbers joined by a dot")),
        (vec!["--version", "v1.2"], refused("\"v1.2\" is not a version <X.Y>: two whole numbers joined by a dot")),
        (vec!["--version", ".2"], refused("\".2\" is not a version <X.Y>: two whole numbers joined by a dot")),
        (vec!["--version", "1."], refused("\"1.\" is not a version <X.Y>: two whole numbers joined by a dot")),
        (vec!["--version", "1.2 "], refused("\"1.2 \" is not a version <X.Y>: two whole numbers joined by a dot")),
        (
            vec!["--version", "\u{0661}.2"],
            refused("\"\u{0661}.2\" is not a version <X.Y>: two whole numbers joined by a dot"),
        ),
        (vec!["--feature", "--from"], refused("--from needs a revision: <rev> or <role>=<rev>")),
        (vec!["--feature", "--from", "--dry-run"], refused("--from needs a revision: <rev> or <role>=<rev>")),
        (vec!["--feature", "--from", "a", "--from", "b"], refused("--from b is given after another --from <rev>")),
        (
            vec!["--feature", "--from", "develop=a", "--from", "develop=b"],
            refused("--from develop=<rev> is given twice for the role develop"),
        ),
        (vec!["--feature", "--from", "=a"], refused("--from =a needs both a role and a revision: <role>=<rev>")),
        (
            vec!["--feature", "--from", "develop="],
            refused("--from develop= needs both a role and a revision: <role>=<rev>"),
        ),
        (vec!["--feature", "--policy-at"], refused("--policy-at needs a commit")),
        (vec!["--feature", "--policy-at", "a", "--policy-at", "b"], refused("--policy-at is given twice")),
        (
            vec!["--feature", "--dry-run", "--dry-run"],
            Ok(AddReleaseWords { ask: ReleaseAsk::Feature, from: None, role_froms: Vec::new(), policy_at: None, dry_run: true }),
        ),
        (vec!["--feature", "--sample", "develop-only"], refused("unexpected word \"--sample\"")),
        (vec!["--feature", "--force"], refused("unexpected word \"--force\"")),
        (vec!["--feature", "extra"], refused("unexpected word \"extra\"")),
    ];
    for (input, expected) in rows {
        assert_eq!(parse(&input), expected, "{input:?}");
    }
}
