use wuji_types::Oid;

use super::{pinned_next_lines, IdSource, PinnedNext, PinnedRole};
use crate::release::policy::LineVersion;

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

#[test]
fn pinned_next_lines_gives_each_role_its_wording() {
    let rows = [
        ("develop", 'a', IdSource::UnfinishedPlan { at: 1766534400 },
         "develop keeps aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa from the unfinished plan of 1766534400"),
        ("candidate", 'b', IdSource::LineRecord,
         "candidate takes bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb from the line record: no plan for this line is logged in this clone"),
        ("docs", 'c', IdSource::LocalCopy,
         "docs adopts cccccccccccccccccccccccccccccccccccccccc from the local copy: no plan for this line is logged in this clone"),
        ("hotfix", 'd', IdSource::NewInRun,
         "hotfix starts at dddddddddddddddddddddddddddddddddddddddd, new in this run: no earlier id was found"),
        ("staging", 'e', IdSource::Given,
         "staging takes eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee from --from"),
        ("release", 'f', IdSource::Base { branch: "develop".into() },
         "release takes ffffffffffffffffffffffffffffffffffffffff from develop"),
    ];
    let next = PinnedNext {
        version: LineVersion { major: 1, minor: 3 },
        from: rows
            .iter()
            .map(|(role, c, source, _)| PinnedRole { role: role.to_string(), id: id(*c), source: source.clone() })
            .collect(),
        policy_at: id('9'),
    };
    let want: Vec<&str> = rows.iter().map(|row| row.3).collect();
    assert_eq!(pinned_next_lines(&next), want);
}
