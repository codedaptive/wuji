// codechi:test zit
use crate::{json, support::{fixture_partners::Partners, raw, write, REQUEST, ZONE}};

#[test]
fn join_origin_replays_only_request_commits_onto_moved_zone() {
    let clipped: (&[u8], &[u8], &[u8]) = (b"2\n", b"c1\nc2\n",
        b"Cargo.toml\nsrc/core/c.txt\nsrc/core/own1\nsrc/core/own2\nsrc/core/zone0\nsrc/core/zone1\nweb/w.txt\n");
    let unclipped: (&[u8], &[u8], &[u8]) = (b"4\n", b"advance\nadvance\nc1\nc2\n",
        b"Cargo.toml\nsrc/core/c.txt\nsrc/core/dev1\nsrc/core/dev2\nsrc/core/own1\nsrc/core/own2\nsrc/core/zone0\nsrc/core/zone1\nweb/w.txt\n");
    for (origin_kept, (count, subjects, files)) in [(true, clipped), (false, unclipped)] {
        let f = Partners::new();
        f.advance(ZONE, &[("src/core/zone0", b"zone0\n")]);
        json::check(f.cut(&[]), "folder", 0, "made");
        raw(&f.git, &["update-ref", "refs/heads/main", f.base.as_str()]);
        f.advance("refs/heads/main", &[("src/core/dev1", b"dev1\n")]);
        let origin = f.advance("refs/heads/main", &[("src/core/dev2", b"dev2\n")]);
        raw(&f.local(), &["read-tree", "--reset", "-u", origin.as_str()]);
        raw(&f.git, &["update-ref", REQUEST, origin.as_str()]);
        for (path, subject) in [("src/core/own1", "c1"), ("src/core/own2", "c2")] {
            write(&f.request, path, subject.as_bytes());
            raw(&f.local(), &["add", "--sparse", path]);
            raw(&f.local(), &["commit", "-qm", subject]);
        }
        if !origin_kept {
            raw(&f.git, &["checkout", "-q", "--detach"]);
            raw(&f.git, &["update-ref", "-d", "refs/heads/main"]);
        }
        let zone = f.advance(ZONE, &[("src/core/zone1", b"zone1\n")]);
        json::check(f.app("join"), "join", 0, "rebased");
        assert_eq!(f.zone(), zone, "origin kept {origin_kept}");
        let range = format!("{zone}..{REQUEST}");
        assert_eq!(raw(&f.git, &["rev-list", "--count", &range]), count, "origin kept {origin_kept}");
        assert_eq!(raw(&f.git, &["log", "--reverse", "--format=%s", &range]), subjects, "origin kept {origin_kept}");
        assert_eq!(raw(&f.git, &["ls-tree", "-r", "--name-only", REQUEST]), files, "origin kept {origin_kept}");
    }
}
