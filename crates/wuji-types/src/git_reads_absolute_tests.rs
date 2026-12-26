// codechi:test zut
use crate::git_reads_absolute;

#[test]
fn git_reads_absolute_judges_by_text_under_each_os() {
    for (text, windows, expected) in [
        ("/srv/hooks", false, true),
        ("hooks", false, false),
        ("", false, false),
        ("C:/x", false, false),
        (r"\x", false, false),
        ("~/x", false, false),
        ("/x", true, true),
        (r"\x", true, true),
        (r"\\server\share", true, true),
        (r"\\?\C:\x", true, true),
        (r"C:\x", true, true),
        ("C:/x", true, true),
        ("z:/x", true, true),
        ("C:x", true, false),
        ("C:", true, false),
        ("1:/x", true, false),
        ("é:/x", true, false),
        ("hooks", true, false),
        ("", true, false),
    ] {
        assert_eq!(git_reads_absolute(text, windows), expected, "text={text:?}, windows={windows}");
    }
}
