// codechi:test zut
use std::path::{Path, PathBuf};

use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::Oid;

use super::with_fresh_replay;

const TIP: &str = "0123456789abcdef0123456789abcdef01234567";

fn text(name: &str, value: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}

fn refused(next: &str, fields: Vec<(String, OutValue)>) -> Report {
    Report {
        verb: "resolve".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec!["the pause is off the line".to_string()],
        owner: Some("this request".to_string()),
        next: next.to_string(),
        fields,
    }
}

#[test]
fn with_fresh_replay_gives_one_full_field_and_the_new_next() {
    let fallback = || ("fresh_replay".to_string(), OutValue::Object(vec![text("tip", TIP)]));
    let settled = || ("settled".to_string(), OutValue::Texts(Vec::new()));
    let full = |files: &[&str], state: &str| {
        let files = OutValue::Texts(files.iter().map(ToString::to_string).collect());
        let object = vec![text("tip", TIP), ("files".to_string(), files), text("state", state)];
        ("fresh_replay".to_string(), OutValue::Object(object))
    };
    let rows = [
        (
            "a request's fallback is replaced",
            vec![fallback()],
            vec!["src/file"],
            "/g/wuji-join.json",
            "ccwuji join",
            "put src/file back as 0123456789ab has them (remove those it lacks), remove /g/wuji-join.json by hand, \
             then ccwuji join",
            vec![full(&["src/file"], "/g/wuji-join.json")],
        ),
        (
            "a zone's other field is kept and a file named twice is listed once",
            vec![fallback(), settled()],
            vec!["src/b", "src/a", "src/b"],
            "/g/wuji-zone-replay.json",
            "ccwuji after-publish --move b",
            "put src/a, src/b back as 0123456789ab has them (remove those it lacks), remove /g/wuji-zone-replay.json \
             by hand, then ccwuji after-publish --move b",
            vec![settled(), full(&["src/a", "src/b"], "/g/wuji-zone-replay.json")],
        ),
    ];
    for (case, before, files, state, then, next, after) in rows {
        let files: Vec<PathBuf> = files.into_iter().map(PathBuf::from).collect();
        let report =
            with_fresh_replay(refused("old next", before), &Oid::parse(TIP).unwrap(), &files, Path::new(state), then);
        assert_eq!(report, refused(next, after), "{case}");
    }
}
