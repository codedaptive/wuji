use super::render_line_name::render_line_name;
use super::LineVersion;

#[test]
fn render_line_name_rows() {
    let rows = [
        ("develop-{major}.{minor}.x", 1, 2, "develop-1.2.x"),
        ("candidate-{major}.{minor}.x", 10, 0, "candidate-10.0.x"),
        ("r{minor}-{major}-{minor}", 3, 7, "r7-3-7"),
        ("v{major}.{minor}.{patch}", 4, 5, "v4.5.{patch}"),
        ("plain", 1, 1, "plain"),
    ];
    for (template, major, minor, expected) in rows {
        assert_eq!(render_line_name(template, &LineVersion { major, minor }), expected, "{template}");
    }
}
