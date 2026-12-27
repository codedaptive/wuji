// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::{BuildDirClone, DENIED};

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
    assert_eq!(
        m.clone_tree(Path::new("/p"), Path::new("/f"), "build"),
        BuildDirClone::Refused {
            dir: "build".into(),
            why: format!("clonefile refused: {DENIED}"),
        }
    );
    assert_eq!(m.tree(), before);
}

#[test]
fn clone_tree_refuses_a_marked_holder() {
    let m = Memory::new();
    m.write_whole(Path::new("/p/build/out/app"), b"file").unwrap();
    m.create_dir_all(Path::new("/f/build")).unwrap();
    m.refuse_listing("/f/build");
    let before = m.tree();
    assert_eq!(
        m.clone_tree(Path::new("/p"), Path::new("/f"), "build/out"),
        BuildDirClone::Refused {
            dir: "build/out".into(),
            why: format!("clonefile refused: {DENIED}"),
        }
    );
    assert_eq!(m.tree(), before);
}

#[test]
fn clone_tree_names_a_marked_ancestor_of_its_holder() {
    let m = Memory::new();
    m.write_whole(Path::new("/p/a/b/out/app"), b"file").unwrap();
    m.create_dir_all(Path::new("/f/a")).unwrap();
    m.refuse_listing("/f/a");
    let before = m.tree();
    assert_eq!(
        m.clone_tree(Path::new("/p"), Path::new("/f"), "a/b/out"),
        BuildDirClone::Refused {
            dir: "a/b/out".into(),
            why: format!("could not make {}: {DENIED}; nothing copied", Path::new("/f").join("a/b").display()),
        }
    );
    assert_eq!(m.tree(), before);
}

#[test]
fn clone_tree_names_a_marked_folder_root() {
    let m = Memory::new();
    m.write_whole(Path::new("/p/target/app"), b"file").unwrap();
    m.create_dir_all(Path::new("/f")).unwrap();
    m.refuse_listing("/f");
    let before = m.tree();
    assert_eq!(
        m.clone_tree(Path::new("/p"), Path::new("/f"), "target"),
        BuildDirClone::Refused {
            dir: "target".into(),
            why: format!("could not open /f: {DENIED}; nothing copied"),
        }
    );
    assert_eq!(m.tree(), before);
}

#[test]
fn clone_tree_answers_absent_for_a_source_under_a_marked_parent() {
    let mut failed = Vec::new();
    for (row, source, marked, dir) in [
        ("marked source holder", "/p/build/out/app", "/p/build", "build/out"),
        ("marked parent root", "/p/target/app", "/p", "target"),
    ] {
        if std::panic::catch_unwind(|| {
            let m = Memory::new();
            m.write_whole(Path::new(source), b"file").unwrap();
            m.create_dir_all(Path::new("/f")).unwrap();
            m.refuse_listing(marked);
            let before = m.tree();
            assert_eq!(
                m.clone_tree(Path::new("/p"), Path::new("/f"), dir),
                BuildDirClone::Absent { dir: dir.into() },
                "{row}"
            );
            assert_eq!(m.tree(), before, "{row}");
        }).is_err() { failed.push(row); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn clone_tree_does_not_keep_a_target_under_a_mark() {
    let m = Memory::new();
    m.write_whole(Path::new("/p/build/out/app"), b"file").unwrap();
    m.write_whole(Path::new("/f/build/out/x"), b"file").unwrap();
    m.refuse_listing("/f/build");
    let before = m.tree();
    assert_eq!(
        m.clone_tree(Path::new("/p"), Path::new("/f"), "build/out"),
        BuildDirClone::Refused {
            dir: "build/out".into(),
            why: format!("clonefile refused: {DENIED}"),
        }
    );
    assert_eq!(m.tree(), before);
}

#[test]
fn clone_tree_answers_absent_for_a_linked_ancestor_under_a_marked_parent() {
    let mut failed = Vec::new();
    for (row, marked, link, dir) in [
        ("marked folder under the parent root", "/p/locked", "/p/locked/build", "locked/build/out"),
        ("marked parent root", "/p", "/p/build", "build/out"),
    ] {
        if std::panic::catch_unwind(|| {
            let m = Memory::new();
            m.write_whole(Path::new("/target/out/app"), b"file").unwrap();
            m.create_dir_all(Path::new(marked)).unwrap();
            m.make_link(Path::new("/target"), Path::new(link));
            m.create_dir_all(Path::new("/f")).unwrap();
            m.refuse_listing(marked);
            let before = m.tree();
            assert_eq!(
                m.clone_tree(Path::new("/p"), Path::new("/f"), dir),
                BuildDirClone::Absent { dir: dir.into() },
                "{row}"
            );
            assert_eq!(m.tree(), before, "{row}");
        }).is_err() { failed.push(row); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn clone_tree_names_a_marked_folder_root_past_a_link_beneath_it() {
    let m = Memory::new();
    m.write_whole(Path::new("/p/build/out/app"), b"file").unwrap();
    m.create_dir_all(Path::new("/f")).unwrap();
    m.make_link(Path::new("target"), Path::new("/f/build"));
    m.refuse_listing("/f");
    let before = m.tree();
    assert_eq!(
        m.clone_tree(Path::new("/p"), Path::new("/f"), "build/out"),
        BuildDirClone::Refused {
            dir: "build/out".into(),
            why: format!("could not open /f: {DENIED}; nothing copied"),
        }
    );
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
