// codechi:test zut

use super::hook_interpreter;

#[test]
fn names_the_interpreter_of_the_first_line() {
    let rows: [(&[u8], Option<&str>); 8] = [
        (b"#!/bin/sh\nexec x\n", Some("sh")),
        (b"#!/bin/sh\r\n", Some("sh")),
        (b"#!/usr/bin/env bash\n", Some("env")),
        (b"#!C:\\Git\\usr\\bin\\bash.exe -e\n", Some("bash.exe")),
        (b"#!/bin/sh", None),
        (b"#!sh\n", None),
        (b"exec ccwuji\n", None),
        (b"", None),
    ];
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(head, expected)| {
            let got = hook_interpreter(head);
            (got.as_deref() != *expected)
                .then(|| format!("{:?}: got {got:?}, expected {expected:?}", String::from_utf8_lossy(head)))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
