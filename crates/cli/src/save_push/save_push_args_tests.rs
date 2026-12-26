use std::path::PathBuf;
use super::save_push_args;
use verbs::report::ExitCode;

type Row<'a> = (&'a str, &'a [&'a str], Option<(&'a str, &'a [&'a str])>, Option<ExitCode>);

#[test]
fn save_push_args_accepts_optional_sentence_and_requires_one_for_paths() {
    let rows: &[Row] = &[
        ("no-args", &[], None, None),
        ("sentence", &["save changes"], Some(("save changes", &[])), None),
        ("paths", &["save changes", "--path", "a", "--path=b"], Some(("save changes", &["a", "b"])), None),
        ("path-alone", &["--path", "x"], None, Some(ExitCode::Usage)),
        ("equals-path-alone", &["--path=x"], None, Some(ExitCode::Usage)),
        ("valueless-path", &["save changes", "--path"], None, Some(ExitCode::Usage)),
        ("two-words", &["save", "changes"], None, Some(ExitCode::Refused)),
    ];
    for (name, input, expected, error) in rows {
        let words = input.iter().map(|word| word.to_string()).collect::<Vec<_>>();
        match save_push_args(&words, false) {
            Ok(answer) => {
                assert_eq!(*error, None, "{name}");
                let expected = expected.map(|(sentence, paths)| (sentence, paths.iter().map(PathBuf::from).collect()));
                assert_eq!(answer, expected, "{name}");
            }
            Err(report) => {
                assert_eq!(Some(report.exit), *error, "{name}");
                assert_eq!(report.verb, "save-push", "{name}");
                assert_eq!(report.outcome, if *error == Some(ExitCode::Usage) { "usage" } else { "refused" }, "{name}");
                if *error == Some(ExitCode::Usage) {
                    assert_eq!(
                        report.next,
                        "ccwuji save-push [\"<sentence>\" [--path <path>]...] [--key <key>] [--json]",
                        "{name}"
                    );
                }
                if *error == Some(ExitCode::Refused) {
                    assert_eq!(report.lines, ["save takes one sentence, quoted as one argument", "nothing ran"], "{name}");
                }
            }
        }
    }
}
