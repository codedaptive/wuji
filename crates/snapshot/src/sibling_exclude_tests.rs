// codechi:test rit
use crate::sibling_exclude::sibling_exclude;
use crate::sibling_step::SiblingStep::*;
use gitio::Exclude::{Folder, Path};

#[test]
fn sibling_exclude_cases() {
    let named = [
        vec!["a".into(), "x".into(), "f".into()],
        vec!["A".into()],
        vec!["café".into(), "f".into()],
        vec!["b".into(), "café".into()],
        vec!["d".into(), "雪".into(), "g".into()],
    ];
    for (entry, is_folder, expected) in [
        ("cafe\u{301}", true, List),
        ("b/cafe\u{301}", false, Keep),
        ("雪/f", false, Keep),
        ("é/g", true, List),
        ("z", true, Exclude(Folder("z".into()))),
        (".GIT", true, Keep),
        ("a/.gitignore", false, Keep),
        (".gitattributes", false, Keep),
        (".gitmodules", false, Keep),
        ("a/X/F", false, Keep),
        ("a", true, Keep),
        ("A/x", true, List),
        ("a/x", false, Keep),
        ("a/Y", false, Exclude(Path("a/Y".into()))),
        ("x", false, Exclude(Path("x".into()))),
        ("x", true, List),
        ("X/f", true, List),
        ("a/y", true, Exclude(Folder("a/y".into()))),
        ("y", true, Exclude(Folder("y".into()))),
        ("a/f", true, Exclude(Folder("a/f".into()))),
    ] {
        let parts: Vec<_> = entry.split('/').map(str::to_owned).collect();
        assert_eq!(sibling_exclude(&named, &parts, is_folder), expected, "{entry} folder={is_folder}");
    }
}
