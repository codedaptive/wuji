// codechi:test zut

use std::path::Path;
use wuji_types::Oid;
use super::rewritten_base_line;

#[test]
fn rewritten_base_line_names_the_folder_and_base() {
    let rows = [
        ("request", "/w/cli", "0123456789abcdef0123456789abcdef01234567", "the folder record of /w/cli was rewritten to base 0123456789abcdef0123456789abcdef01234567"),
        ("checkout", "/w/checkout", "abcdef0123456789abcdef0123456789abcdef01", "the folder record of /w/checkout was rewritten to base abcdef0123456789abcdef0123456789abcdef01"),
    ];
    for (case, folder, base, expected) in rows {
        assert_eq!(rewritten_base_line(Path::new(folder), &Oid::parse(base).unwrap()), expected, "{case}");
    }
}
