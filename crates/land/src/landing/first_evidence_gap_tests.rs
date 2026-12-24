// codechi:test zut

use super::first_evidence_gap;
use crate::evidence::EvidenceGap;
use wuji_types::Oid;

const A: &str = "1111111111111111111111111111111111111111";
const B: &str = "2222222222222222222222222222222222222222";

fn gap(commit: &str, name: &str) -> EvidenceGap {
    EvidenceGap { commit: Oid::parse(commit).unwrap(), name: name.to_string() }
}

type Row = (&'static str, Vec<EvidenceGap>, Option<(&'static str, Vec<&'static str>)>);

#[test]
fn first_evidence_gap_names_the_first_commit_and_its_names() {
    let rows: Vec<Row> = vec![
        ("no gaps", vec![], None),
        ("one name", vec![gap(A, "approval")], Some((A, vec!["approval"]))),
        (
            "two names of one commit, in the order given",
            vec![gap(A, "ccjin-proven"), gap(A, "approval")],
            Some((A, vec!["ccjin-proven", "approval"])),
        ),
        (
            "two commits: the first one's names only",
            vec![gap(B, "ccjin-proven"), gap(A, "approval"), gap(B, "review")],
            Some((B, vec!["ccjin-proven", "review"])),
        ),
    ];
    for (case, gaps, expected) in rows {
        let expected =
            expected.map(|(commit, names)| (Oid::parse(commit).unwrap(), names.into_iter().map(String::from).collect()));
        assert_eq!(first_evidence_gap(gaps), expected, "{case}");
    }
}
