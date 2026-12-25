// codechi:test zut
use std::cell::Cell;

type Row<'a> = (&'a str, &'a str, &'a str, Result<&'a str, &'static str>, Result<bool, &'static str>, u32);

#[test]
fn dropped_as_emptied() {
    use crate::{dropped_as_emptied, Oid};

    let running = "3333333333333333333333333333333333333333";
    let parent = "4444444444444444444444444444444444444444";
    let other = "5555555555555555555555555555555555555555";
    let rows: [Row; 5] = [
        ("emptied by the replay", running, other, Ok(parent), Ok(true), 1),
        ("already empty at its source", running, parent, Ok(parent), Ok(false), 1),
        ("differs from the running tip, source changed its parent", other, other, Ok(parent), Ok(false), 0),
        ("differs from the running tip, already empty at its source", other, parent, Ok(parent), Ok(false), 0),
        ("the parent read fails", running, other, Err("no parent"), Err("no parent"), 1),
    ];
    for (case, merged, source, parent_result, expected, expected_calls) in rows {
        let calls = Cell::new(0);
        let result = dropped_as_emptied(
            &Oid::parse(merged).unwrap(),
            &Oid::parse(running).unwrap(),
            &Oid::parse(source).unwrap(),
            || {
                calls.set(calls.get() + 1);
                parent_result.map(|tree| Oid::parse(tree).unwrap())
            },
        );
        assert_eq!(result, expected, "{case}");
        assert_eq!(calls.get(), expected_calls, "{case}");
    }
}
