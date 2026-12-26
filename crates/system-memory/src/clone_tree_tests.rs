// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::BuildDirClone;

#[test]
fn clone_tree_refusals() {
    let m = Memory::new();
    let copy = |dir| m.clone_tree(Path::new("/p"), Path::new("/f"), dir);
    m.make_link(Path::new("target"), Path::new("/f/build"));
    for (dir, why) in [
        ("../out", r#"build dir "../out" is not a relative path inside the folder"#),
        ("build/out", r#"the folder's "build", an ancestor of build dir "build/out", is a symlink; nothing copied"#),
        ("build/out", r#"the parent's "build", an ancestor of build dir "build/out", is a symlink; nothing copied"#),
        ("build", r#"the parent's build dir "build" is a symlink; a clone would point into the parent"#),
    ] {
        assert_eq!(copy(dir), BuildDirClone::Refused { dir: dir.into(), why: why.into() });
        if dir == "build/out" {
            m.make_link(Path::new("target"), Path::new("/p/build"));
        }
    }
}

#[test]
fn clone_tree_refuses_marked_source() {
    let m = Memory::new();
    m.write_whole(Path::new("/p/build/app"), b"file").unwrap();
    m.create_dir_all(Path::new("/f")).unwrap();
    m.refuse_listing("/p/build");
    let before = m.tree();
    let result = m.clone_tree(Path::new("/p"), Path::new("/f"), "build");
    let BuildDirClone::Refused { dir, why } = result else { panic!("unexpected result: {result:?}") };
    assert_eq!(dir, "build");
    assert!(why.starts_with("clonefile refused:"), "{why}");
    assert_eq!(m.tree(), before);
}

#[test]
fn clone_tree_copies_the_executable_mark() {
    let m = Memory::new();
    m.write_whole_executable(Path::new("/p/build/app"), b"file").unwrap();
    assert_eq!(m.clone_tree(Path::new("/p"), Path::new("/f"), "build"),
        BuildDirClone::Copied { dir: "build".into() });
    assert_eq!(m.tree()[Path::new("/f/build/app")], crate::Node::File(b"file".to_vec(), 0, 1));
}
