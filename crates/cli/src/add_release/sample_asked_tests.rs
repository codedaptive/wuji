// codechi:test zut

use super::sample_asked;
use verbs::args::UsageError;

fn refused(reason: &str) -> Option<Result<String, UsageError>> {
    Some(Err(UsageError { verb: Some("add-release".to_string()), reason: reason.to_string(), json: false }))
}

#[test]
fn sample_asked_answers_only_add_release_with_sample() {
    let rows: Vec<(Vec<&str>, Option<Result<String, UsageError>>)> = vec![
        (vec!["add-release", "--sample", "develop-candidate"], Some(Ok("develop-candidate".to_string()))),
        (vec!["add-release", "--sample", "develop-only"], Some(Ok("develop-only".to_string()))),
        (
            vec!["add-release", "--sample", "nosuch"],
            refused("\"nosuch\" is not a sample; the samples are develop-candidate and develop-only"),
        ),
        (vec!["add-release", "--sample"], refused("--sample needs a sample name: develop-candidate or develop-only")),
        (
            vec!["add-release", "--sample", "develop-only", "--json"],
            refused("--sample takes no other word, and \"--json\" was given"),
        ),
        (
            vec!["--json", "add-release", "--sample", "develop-only"],
            refused("--sample takes no other word, and \"--json\" was given"),
        ),
        (
            vec!["--actor", "x", "add-release", "--sample", "develop-only"],
            refused("--sample takes no other word, and \"--actor\" was given"),
        ),
        (
            vec!["add-release", "--feature", "--sample", "develop-only"],
            refused("--sample takes no other word, and \"--feature\" was given"),
        ),
        (
            vec!["add-release", "--sample", "--json"],
            refused("--sample takes no other word, and \"--json\" was given"),
        ),
        (
            vec!["add-release", "--sample", "develop-only", "--sample", "develop-only"],
            refused("--sample takes no other word, and \"--sample\" was given"),
        ),
        (
            vec!["add-release", "--sample", "develop-only", "--", "x"],
            refused("--sample takes no other word, and \"--\" was given"),
        ),
        (vec![], None),
        (vec!["add-release", "--feature"], None),
        (vec!["releases", "--sample", "develop-only"], None),
        (vec!["add-release", "--", "--sample", "develop-only"], None),
        (vec!["--sample", "develop-only"], None),
        (vec!["--actor", "x", "--json"], None),
    ];
    for (input, expected) in rows {
        let argv = input.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(sample_asked(&argv), expected, "{input:?}");
    }
}
