// codechi:test zut

use super::write_json_strings;

fn written(items: &[&str]) -> String {
    let mut out = String::from(">");
    write_json_strings(&mut out, &items.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    out
}

#[test]
fn write_json_strings_rows() {
    let rows: &[(&[&str], &str)] = &[
        (&[], ">[]"),
        (&["main"], r#">["main"]"#),
        (&["b", "a\"x", "", "t\tu"], r#">["b","a\"x","","t\tu"]"#),
    ];
    for (items, want) in rows {
        assert_eq!(written(items), *want, "items {items:?}");
    }
}
