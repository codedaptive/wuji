// codechi:test zut

use wuji_types::LineHunk;
use super::{hunk_home, HunkPlace};

const REWRITABLE: &[&str] = &["A", "B"];
const IN_ZONE: &str = "the commit that last touched these lines is already in the zone";
const IN_TOPIC: &str = "the commit that last touched these lines is already in topic";

type Row = (&'static str, LineHunk, Vec<Option<&'static str>>, HunkPlace<&'static str>);

fn hunk(old_start: usize, old_count: usize) -> LineHunk {
    LineHunk { old_start, old_count, new_start: old_start, new_count: 1 }
}

#[test]
fn each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why() {
    let no_commit = HunkPlace::Left("no commit of this request touched these lines".to_string());
    let two_commits = HunkPlace::Left("more than one commit of this request last touched these lines".to_string());
    let in_zone = HunkPlace::Left(IN_ZONE.to_string());
    let rows: Vec<Row> = vec![
        ("one commit, a replacement", hunk(1, 2), vec![Some("B"), Some("A"), Some("A")], HunkPlace::Home("A")),
        ("an insertion between two lines of one commit", hunk(1, 0), vec![Some("A"), Some("A")], HunkPlace::Home("A")),
        ("a line from before the base", hunk(0, 2), vec![None, Some("A")], no_commit.clone()),
        ("a line of a commit the zone holds", hunk(0, 1), vec![Some("Z"), Some("A")], in_zone.clone()),
        ("lines of two commits", hunk(0, 2), vec![Some("A"), Some("B")], two_commits.clone()),
        ("an insertion at the top beside one line", hunk(0, 0), vec![Some("A"), Some("B")], HunkPlace::Home("A")),
        ("an insertion at the end beside one line", hunk(2, 0), vec![Some("A"), Some("B")], HunkPlace::Home("B")),
        ("an insertion into an empty file", hunk(0, 0), vec![], no_commit.clone()),
        ("an insertion between two commits' lines", hunk(1, 0), vec![Some("A"), Some("B")], two_commits),
        ("an insertion beside a line from before the base", hunk(1, 0), vec![None, Some("A")], no_commit.clone()),
        ("an insertion between two lines the zone holds", hunk(1, 0), vec![Some("Z"), Some("Z")], in_zone.clone()),
        ("an origin none outranks two commits", hunk(0, 3), vec![Some("A"), None, Some("B")], no_commit.clone()),
        ("one the zone holds outranks two commits", hunk(0, 2), vec![Some("Z"), Some("A")], in_zone.clone()),
        ("an origin none outranks one the zone holds", hunk(0, 2), vec![Some("Z"), None], no_commit),
        ("one the zone holds outranks two commits after it", hunk(0, 3), vec![Some("A"), Some("B"), Some("Z")], in_zone),
        ("a deletion of lines of one commit", hunk(2, 1), vec![Some("B"), Some("B"), Some("A")], HunkPlace::Home("A")),
    ];
    for (name, hunk, origins, expected) in rows {
        assert_eq!(hunk_home(&hunk, &origins, REWRITABLE, IN_ZONE), expected, "{name}");
    }
    let in_topic = hunk_home(&hunk(0, 1), &[Some("Z"), Some("A")], REWRITABLE, IN_TOPIC);
    assert_eq!(in_topic, HunkPlace::Left(IN_TOPIC.to_string()), "a line of a commit the parent holds");
}
