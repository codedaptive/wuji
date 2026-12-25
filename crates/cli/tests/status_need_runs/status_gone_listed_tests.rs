use crate::{json::check, observe::{peer, status}, support::{write, Fixture}};

#[test]
fn status_reports_live_overlap_when_another_peer_folder_is_gone() {
    let f = Fixture::new();
    f.save_topic();
    let live = peer(&f, "live-peer", &["src".into(), "sub".into()]);
    write(&live, "src/file", b"live peer work\n");
    check(f.command(&live, &["--json", "save", "Save live peer"]).output().unwrap(), "save", 0, "saved");
    let gone = peer(&f, "gone-peer", &["sub".into()]);
    std::fs::remove_dir_all(gone).unwrap();

    let report = status(&f, "saved");
    assert_eq!(report.strings("overlaps"), &["live-peer"]);
    assert_eq!(report.strings("overlap_paths"), &["src/file"]);
}
