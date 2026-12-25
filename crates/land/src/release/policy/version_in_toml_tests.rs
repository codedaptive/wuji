use super::version_in_toml::version_in_toml;
use super::FullVersion;

#[test]
fn version_in_toml_rows() {
    let v = |major, minor, patch| Some(FullVersion { major, minor, patch });
    let rows = [
        ("[package]\nname = \"x\"\nversion = \"3.2.4\"\n", "package.version", v(3, 2, 4)),
        ("package = { version = \"1.0.7\" }\n", "package.version", v(1, 0, 7)),
        ("version = \"2.1.0\"\n", "version", v(2, 1, 0)),
        ("[package]\nversion = \"3.2\"\n", "package.version", None),
        ("[package]\nversion = 3\n", "package.version", None),
        ("[package]\nversion.workspace = true\n", "package.version", None),
        ("[package]\nname = \"x\"\n", "package.version", None),
        ("version = \"3.2.4\"\n", "package.version", None),
        ("[package\nversion = \"3.2.4\"\n", "package.version", None),
    ];
    for (text, key, expected) in rows {
        assert_eq!(version_in_toml(text, key), expected, "{text:?} {key}");
    }
}
