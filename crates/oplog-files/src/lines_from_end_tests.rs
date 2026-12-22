// codechi:test zut
use super::lines_from_end::lines_from_end;
use std::{cell::Cell, io::{self, Cursor, Read, Seek, SeekFrom}, rc::Rc};

#[test]
fn lines_from_end_cases() {
    let cases: &[(&[u8], &[&[u8]])] = &[
        (b"", &[]), (b"a\n", &[b"a"]), (b"a\nb", &[b"b", b"a"]),
        (b"a\n\nbb\nccc\n", &[b"ccc", b"bb", b"a"]),
    ];
    for &(input, expected) in cases {
        for chunk in [1, 2, 3, 64] {
            let got: Vec<_> = lines_from_end(Cursor::new(input), chunk).collect::<Result<_, _>>().unwrap();
            assert_eq!(got, expected, "input={input:?}, chunk={chunk}");
        }
    }
    for input in [b"\n\n".as_slice(), b"a\nb\nc", b"\na\n\nb\n", b"abcdefghijk\nx\n"] {
        let expected: Vec<_> = input.split(|b| *b == b'\n').filter(|s| !s.is_empty()).rev().collect();
        for chunk in 1..=8 {
            let got: Vec<_> = lines_from_end(Cursor::new(input), chunk).collect::<Result<_, _>>().unwrap();
            assert_eq!(got, expected, "input={input:?}, chunk={chunk}");
        }
    }
}

struct TrackedReader {
    cursor: Cursor<Vec<u8>>,
    lowest: Rc<Cell<u64>>,
}

impl Read for TrackedReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.lowest.set(self.lowest.get().min(self.cursor.position()));
        self.cursor.read(buf)
    }
}

impl Seek for TrackedReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> { self.cursor.seek(pos) }
}

#[test]
fn lines_from_end_reads_lazily() {
    let bytes = b"a long line of log data\n".repeat(1000);
    let len = bytes.len() as u64;
    let lowest = Rc::new(Cell::new(len));
    let reader = TrackedReader { cursor: Cursor::new(bytes), lowest: lowest.clone() };
    assert_eq!(lines_from_end(reader, 16).next().unwrap().unwrap(), b"a long line of log data");
    assert!(lowest.get() >= len - 64, "lowest read position: {}", lowest.get());
}

struct BrokenReader { fail_seek: bool }
impl Read for BrokenReader {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> { Err(io::Error::other("read failed")) }
}
impl Seek for BrokenReader {
    fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
        if self.fail_seek { Err(io::Error::other("seek failed")) } else { Ok(1) }
    }
}

#[test]
fn lines_from_end_yields_io_errors() {
    for (fail_seek, expected) in [(true, "seek failed"), (false, "read failed")] {
        let error = lines_from_end(BrokenReader { fail_seek }, 1).next().unwrap().unwrap_err();
        assert_eq!(error.to_string(), expected);
    }
}
