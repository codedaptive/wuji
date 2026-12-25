// codechi:test zut
use crate::test_rows_tests::test_rows;
use crate::FoldersMemory;

#[test]
fn calls() {
    let folders = FoldersMemory::new();
    let mut expected = Vec::new();
    for row in test_rows() {
        folders.set_answer(row.answer);
        (row.call)(&folders);
        expected.push((row.name, row.recorded));
    }
    let calls = folders.calls();
    assert_eq!(calls.len(), expected.len());
    for ((name, recorded), call) in expected.into_iter().zip(calls) {
        assert_eq!(call, recorded, "{name}");
    }
}
