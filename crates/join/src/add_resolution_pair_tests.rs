// codechi:test rit
//! add_resolution_pair: rows of a list, a key, a written blob and the closure's before, each with the list expected:
//! a new key with no entry, a new key with a blob, a listed key written again (its before kept, the closure not
//! called), and the order of the keys kept.

use crate::add_resolution_pair::add_resolution_pair;
use crate::resolution_pair::ResolutionPair;
use gitio::Oid;
use std::cell::Cell;

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

fn pair(key: &str, before: Option<char>, after: char) -> ResolutionPair {
    ResolutionPair { key: key.to_string(), before: before.map(oid), after: oid(after) }
}

#[test]
fn a_key_is_added_or_takes_the_new_after() {
    // (name, list before, key, after, the closure's before, list expected, whether the closure is called)
    let rows = [
        ("new key with none", vec![], "a", '2', None, vec![pair("a", None, '2')], true),
        ("new key with a blob", vec![], "a", '2', Some('1'), vec![pair("a", Some('1'), '2')], true),
        (
            "listed key written again",
            vec![pair("a", Some('1'), '2')],
            "a",
            '3',
            Some('2'),
            vec![pair("a", Some('1'), '3')],
            false,
        ),
        (
            "listed key with no entry written again",
            vec![pair("a", None, '2')],
            "a",
            '3',
            Some('2'),
            vec![pair("a", None, '3')],
            false,
        ),
        (
            "order kept",
            vec![pair("b", Some('1'), '2'), pair("a", None, '4')],
            "c",
            '6',
            Some('5'),
            vec![pair("b", Some('1'), '2'), pair("a", None, '4'), pair("c", Some('5'), '6')],
            true,
        ),
        (
            "a listed key keeps its place",
            vec![pair("b", Some('1'), '2'), pair("a", None, '4'), pair("c", Some('5'), '6')],
            "a",
            '7',
            Some('6'),
            vec![pair("b", Some('1'), '2'), pair("a", None, '7'), pair("c", Some('5'), '6')],
            false,
        ),
    ];
    for (name, mut list, key, after, before, expected, called) in rows {
        let calls = Cell::new(0);
        add_resolution_pair(&mut list, key, &oid(after), || {
            calls.set(calls.get() + 1);
            before.map(oid)
        });
        assert_eq!(list, expected, "{name}");
        assert_eq!(calls.get(), usize::from(called), "{name}");
    }
}
