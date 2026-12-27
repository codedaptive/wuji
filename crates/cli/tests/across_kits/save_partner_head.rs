// codechi:test rit
use crate::{json, support::{fixture_partners::Partners, raw, write, REQUEST}};
use std::fs;
use wuji_api::{GitObjects, GitRefs};

#[test]
fn save_partner_head_stays_on_the_saved_commit_over_the_partner_merge() {
    let f = Partners::new();
    json::check(f.cut(&["web", "--with", "web"]), "folder", 0, "made");
    let merge = f.tip(REQUEST);
    assert_eq!(f.git.commit_info(&merge).unwrap().parents, vec![f.base.clone(), f.web.clone()]);
    write(&f.request, "src/core/c.txt", b"request work\n");
    json::check(f.command(&f.request, &["--json", "save", "Request work"]), "save", 0, "saved");
    let saved = f.tip(REQUEST);
    assert_eq!(f.git.commit_info(&saved).unwrap().parents, vec![merge]);
    assert_eq!(raw(&f.git, &["show", &format!("{saved}:web/w.txt")]), b"web partner\n");
    assert_eq!(raw(&f.git, &["show", &format!("{saved}:src/core/c.txt")]), b"request work\n");
    assert_eq!(f.local().rev_parse("HEAD").unwrap(), Some(saved));
    assert_eq!(fs::read(f.request.join("web/w.txt")).unwrap(), b"web partner\n");
}
