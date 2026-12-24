// codechi:test zut
use super::TestFiles;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn runnable() {
    let rows: [(&str, fn(&TestFiles), &str, bool, bool); 8] = [
        ("append keeps the mark", |f| {
            f.write_whole_executable(Path::new("/r/a"), b"x").unwrap();
            f.append_line(Path::new("/r/a"), b"y").unwrap();
        }, "/r/a", true, true),
        ("append creates a clear file", |f| {
            f.append_line(Path::new("/r/a"), b"y").unwrap();
        }, "/r/a", false, true),
        ("write_whole clears the mark", |f| {
            f.write_whole_executable(Path::new("/r/a"), b"x").unwrap();
            f.write_whole(Path::new("/r/a"), b"y").unwrap();
        }, "/r/a", false, true),
        ("remove_file drops the mark", |f| {
            f.write_whole_executable(Path::new("/r/a"), b"x").unwrap();
            f.remove_file(Path::new("/r/a")).unwrap();
            f.append_line(Path::new("/r/a"), b"y").unwrap();
        }, "/r/a", false, true),
        ("remove_tree drops the marks under it", |f| {
            f.write_whole_executable(Path::new("/r/d/a"), b"x").unwrap();
            f.remove_tree(Path::new("/r/d")).unwrap();
            f.append_line(Path::new("/r/d/a"), b"y").unwrap();
        }, "/r/d/a", false, true),
        ("rename carries a folder's marks", |f| {
            f.write_whole_executable(Path::new("/r/d/a"), b"x").unwrap();
            f.rename(Path::new("/r/d"), Path::new("/r/e")).unwrap();
        }, "/r/e/a", true, true),
        ("a link to a marked file", |f| {
            f.write_whole_executable(Path::new("/r/a"), b"x").unwrap();
            f.make_link(Path::new("a"), Path::new("/r/l"));
        }, "/r/l", true, true),
        ("a link loop", |f| {
            f.make_link(Path::new("l2"), Path::new("/r/l1"));
            f.make_link(Path::new("l1"), Path::new("/r/l2"));
        }, "/r/l1", false, false),
    ];
    for (name, setup, path, unix, elsewhere) in rows {
        let files = TestFiles::default();
        setup(&files);
        let expected = if cfg!(unix) { unix } else { elsewhere };
        assert_eq!(files.runnable(Path::new(path)), expected, "{name}");
    }
}
