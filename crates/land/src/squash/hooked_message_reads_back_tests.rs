// codechi:test zut
//! hooked_message_reads_back: kept trailers and request lines read back, extra trailers after Wuji's are allowed;
//! a missing or changed written trailer, or a later value of one, names that trailer; changed request lines name
//! "requests".

use super::hooked_message_reads_back;

const ID: &str = "c1a2b3c4";
const SOURCE: &str = "4444444444444444444444444444444444444444";

/// A row: its name, the hooked message's trailers, the hooked text, and the part that does not read back (None: Ok).
type Row = (&'static str, Vec<(String, String)>, &'static str, Option<&'static str>);

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

#[test]
fn a_hooked_message_reads_back_only_with_its_trailers_and_requests() {
    let written = pairs(&[("Wuji-Change-Id", ID), ("Wuji-Zone", "land"), ("Wuji-Squash-Of", SOURCE)]);
    let requests = vec!["r1".to_string()];
    let kept = "Fix\n\n- r1: add z\n\nWuji-Change-Id: c1a2b3c4\nWuji-Zone: land\n\
                Wuji-Squash-Of: 4444444444444444444444444444444444444444\n";
    let rows: [Row; 7] = [
        ("all kept", written.clone(), kept, None),
        (
            "missing change id",
            pairs(&[("Wuji-Zone", "land"), ("Wuji-Squash-Of", SOURCE)]),
            "Fix\n\n- r1: add z\n\nWuji-Zone: land\nWuji-Squash-Of: 4444444444444444444444444444444444444444\n",
            Some("Wuji-Change-Id"),
        ),
        (
            "changed zone",
            pairs(&[("Wuji-Change-Id", ID), ("Wuji-Zone", "join"), ("Wuji-Squash-Of", SOURCE)]),
            "Fix\n\n- r1: add z\n\nWuji-Change-Id: c1a2b3c4\nWuji-Zone: join\n\
             Wuji-Squash-Of: 4444444444444444444444444444444444444444\n",
            Some("Wuji-Zone"),
        ),
        (
            "missing squash of",
            pairs(&[("Wuji-Change-Id", ID), ("Wuji-Zone", "land")]),
            "Fix\n\n- r1: add z\n\nWuji-Change-Id: c1a2b3c4\nWuji-Zone: land\n",
            Some("Wuji-Squash-Of"),
        ),
        (
            "extra trailers after Wuji's",
            pairs(&[
                ("Wuji-Change-Id", ID),
                ("Wuji-Zone", "land"),
                ("Wuji-Squash-Of", SOURCE),
                ("Signed-off-by", "a"),
            ]),
            "Fix\n\n- r1: add z\n\nWuji-Change-Id: c1a2b3c4\nWuji-Zone: land\n\
             Wuji-Squash-Of: 4444444444444444444444444444444444444444\nSigned-off-by: a\n",
            None,
        ),
        (
            "request lines changed",
            written.clone(),
            "Fix\n\n- r2: add z\n\nWuji-Change-Id: c1a2b3c4\nWuji-Zone: land\n\
             Wuji-Squash-Of: 4444444444444444444444444444444444444444\n",
            Some("requests"),
        ),
        (
            "later duplicate key with another value",
            pairs(&[
                ("Wuji-Change-Id", ID),
                ("Wuji-Zone", "land"),
                ("Wuji-Squash-Of", SOURCE),
                ("Wuji-Zone", "join"),
            ]),
            "Fix\n\n- r1: add z\n\nWuji-Change-Id: c1a2b3c4\nWuji-Zone: land\n\
             Wuji-Squash-Of: 4444444444444444444444444444444444444444\nWuji-Zone: join\n",
            Some("Wuji-Zone"),
        ),
    ];
    let mut failures = Vec::new();
    for (name, hooked_trailers, hooked, expected) in &rows {
        let got = hooked_message_reads_back(&written, hooked_trailers, &requests, hooked).err();
        let want = expected.map(str::to_string);
        if got != want {
            failures.push(format!("{name}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
