// codechi:test zit
mod support;

use std::fs;
use wuji_api::FileSystem;

struct Row {
    name: &'static str,
    relative_path: &'static str,
    initial: Option<&'static [u8]>,
    lines: &'static [&'static [u8]],
    expected: &'static [u8],
}

#[test]
fn append_line_writes_each_line_on_its_own() {
    let cases = [
        Row { name: "full line", relative_path: "log.jsonl", initial: Some(b"one\n"), lines: &[b"two"], expected: b"one\ntwo\n" },
        Row {
            name: "three appends",
            relative_path: "log.jsonl",
            initial: None,
            lines: &[b"one", b"two", b"three"],
            expected: b"one\ntwo\nthree\n",
        },
    ];

    for Row { name, relative_path, initial, lines, expected } in cases {
        let owner = support::Owner::fresh();
        let path = owner.root.join(relative_path);
        if let Some(bytes) = initial {
            fs::write(&path, bytes).unwrap_or_else(|error| panic!("{name}: setup: {error}"));
        }
        for line in lines {
            owner.system.append_line(&path, line).unwrap_or_else(|error| panic!("{name}: append: {error}"));
        }
        assert_eq!(fs::read(&path).unwrap_or_else(|error| panic!("{name}: read: {error}")), expected, "{name}");
    }
}
