// codechi:test zut
//! savings_log_line: the exact snake_case lines, with the repo and the session as strings or null, JSON-escaped.

use std::path::Path;

use super::savings_log_line;

#[test]
fn savings_log_line_exact() {
    let rows = [
        (
            savings_log_line(
                "2025-11-20T02:40:00Z",
                Some(Path::new("/m/.git")),
                Path::new("/w/req"),
                "status",
                13_592,
                540_252,
                Some("harness"),
            ),
            "{\"time\":\"2025-11-20T02:40:00Z\",\"repo\":\"/m/.git\",\"folder\":\"/w/req\",\"verb\":\"status\",\
             \"output_tokens\":13592,\"baseline_tokens\":540252,\"session\":\"harness\"}\n",
        ),
        (
            savings_log_line(
                "1970-01-01T00:00:00Z",
                Some(Path::new("/m/\"g\\")),
                Path::new("/w/a\"b\\c"),
                "status",
                0,
                0,
                Some("s\"1"),
            ),
            "{\"time\":\"1970-01-01T00:00:00Z\",\"repo\":\"/m/\\\"g\\\\\",\"folder\":\"/w/a\\\"b\\\\c\",\
             \"verb\":\"status\",\"output_tokens\":0,\"baseline_tokens\":0,\"session\":\"s\\\"1\"}\n",
        ),
        (
            savings_log_line("1970-01-01T00:00:00Z", None, Path::new("/w"), "overlap", 1, 2, None),
            "{\"time\":\"1970-01-01T00:00:00Z\",\"repo\":null,\"folder\":\"/w\",\"verb\":\"overlap\",\
             \"output_tokens\":1,\"baseline_tokens\":2,\"session\":null}\n",
        ),
    ];
    let failures: Vec<_> = rows.iter().filter(|(got, want)| got != want).collect();
    assert!(failures.is_empty(), "lines that differ: {failures:#?}");
}
