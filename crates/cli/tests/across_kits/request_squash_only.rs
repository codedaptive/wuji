// codechi:test rit
use crate::{
    evidence::Guarded,
    json::check,
    support::{write, ZONE},
};
use gitio::Git;
use std::{fs, path::Path};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::Oid;

const ORIGIN: &str = "refs/heads/main";
const INTEGRATION: &str = "refs/heads/integration";
const ZONE_SQUASH: &str = "refs/wuji/squash/core";
const DOCS_BRANCH: &str = "refs/heads/req/core/docs";
const DOCS_SQUASH: &str = "refs/wuji/request-squash/core/docs";

#[test]
fn squash_only_land_publish_and_after_publish_preserve_approved_zone_squash() {
    let g = Guarded::new();
    let run = |cwd: &Path, words: &[&str]| {
        let mut command = g.command(
            Path::new(env!("CARGO_BIN_EXE_ccwuji")),
            &["--json"],
        );
        command.current_dir(cwd).args(words);
        check(command.output().unwrap(), words[0], 0, "joined")
    };

    write(&g.h.f.request, "src/file", b"pending zone code\n");
    run(&g.h.f.request, &["join"]);
    let code = g.app(&["squash", "core"], 0, "squashed");
    let code = Oid::parse(code.text("commit")).unwrap();
    let approval_ref = g.record("approval", &code);
    let approval = g.h.f.git.read_ref(&approval_ref).unwrap().unwrap();

    let docs_folder = g.h.f.root.join("docs-request");
    g.app(
        &["folder", "request", "core", "docs", docs_folder.to_str().unwrap(), "--paths", "sub"],
        0,
        "made",
    );
    write(&docs_folder, "sub/README.md", b"independent documentation\n");
    run(&docs_folder, &["join"]);
    let zone_before = g.h.f.git.read_ref(ZONE).unwrap();
    let request_before = g.h.f.git.read_ref(DOCS_BRANCH).unwrap();
    assert_eq!(g.h.f.git.read_ref(ZONE_SQUASH).unwrap(), Some(code.clone()));

    let docs = g.app(&["squash", "core", "--only", "docs"], 0, "squashed");
    assert_eq!(docs.text("request"), "docs");
    assert_eq!(docs.text("ref"), DOCS_SQUASH);
    let docs = Oid::parse(docs.text("commit")).unwrap();
    assert_eq!(g.h.f.git.read_ref(DOCS_SQUASH).unwrap(), Some(docs.clone()));
    assert_eq!(g.h.f.git.read_ref(ZONE).unwrap(), zone_before);
    assert_eq!(g.h.f.git.read_ref(DOCS_BRANCH).unwrap(), request_before);
    assert_eq!(g.h.f.git.read_ref(ZONE_SQUASH).unwrap(), Some(code.clone()));
    assert_eq!(g.h.f.git.read_ref(&approval_ref).unwrap(), Some(approval.clone()));
    assert_eq!(g.h.f.git.read_ref(ORIGIN).unwrap(), Some(g.h.f.base.clone()));
    assert_eq!(g.h.f.git.commit_info(&docs).unwrap().parents, vec![g.h.f.base.clone()]);
    assert_eq!(g.h.f.blob(&docs, "src/file"), b"base\n");
    assert_eq!(g.h.f.blob(&docs, "sub/README.md"), b"independent documentation\n");

    g.record("approval", &docs);
    g.app(&["land", docs.as_str()], 0, "landed");
    assert_eq!(g.h.f.git.read_ref(INTEGRATION).unwrap(), Some(docs.clone()));
    g.record("ccjin-proven", &docs);
    assert!(g.app(&["publish"], 0, "published").flag("pushed"));
    assert_eq!(g.h.f.git.read_ref(ORIGIN).unwrap(), Some(docs.clone()));
    assert_eq!(Git::new(&g.h.bare).read_ref(ORIGIN).unwrap(), Some(docs.clone()));
    assert_eq!(g.h.f.git.read_ref(DOCS_SQUASH).unwrap(), None);
    assert_eq!(g.h.f.git.read_ref(ZONE).unwrap(), zone_before);
    assert_eq!(g.h.f.git.read_ref(ZONE_SQUASH).unwrap(), Some(code.clone()));
    assert_eq!(g.h.f.git.read_ref(&approval_ref).unwrap(), Some(approval.clone()));

    let after_docs = g.app(&["after-publish", "--move", "core"], 0, "after-published");
    assert_eq!(after_docs.strings("moved"), &["core"]);
    assert!(after_docs.strings("conflicted").is_empty());
    assert_eq!(g.h.f.git.read_ref(ZONE_SQUASH).unwrap(), Some(code.clone()));
    assert_eq!(g.h.f.git.read_ref(&approval_ref).unwrap(), Some(approval.clone()));
    assert_eq!(fs::read(g.h.f.zone.join("src/file")).unwrap(), b"pending zone code\n");
    assert_eq!(fs::read(g.h.f.zone.join("sub/README.md")).unwrap(), b"independent documentation\n");
    assert_eq!(g.h.f.blob(&docs, "src/file"), b"base\n");

    g.app(&["land", code.as_str()], 0, "landed");
    let combined = g.h.f.git.read_ref(INTEGRATION).unwrap().unwrap();
    assert_eq!(g.h.f.blob(&combined, "src/file"), b"pending zone code\n");
    assert_eq!(g.h.f.blob(&combined, "sub/README.md"), b"independent documentation\n");
    g.record("ccjin-proven", &combined);
    assert!(g.app(&["publish"], 0, "published").flag("pushed"));
    assert_eq!(g.h.f.git.read_ref(ORIGIN).unwrap(), Some(combined.clone()));
    assert_eq!(Git::new(&g.h.bare).read_ref(ORIGIN).unwrap(), Some(combined.clone()));
    assert_eq!(g.h.f.git.read_ref(ZONE_SQUASH).unwrap(), None);
    let after_code = g.app(&["after-publish", "core"], 0, "after-published");
    assert!(after_code.strings("conflicted").is_empty());
    assert_eq!(g.h.f.git.read_ref(ZONE).unwrap(), Some(combined.clone()));
    assert_eq!(g.h.f.git.read_ref(INTEGRATION).unwrap(), Some(combined));
    assert_eq!(g.h.f.git.read_ref(&approval_ref).unwrap(), Some(approval));
    assert_eq!(fs::read(g.h.f.zone.join("src/file")).unwrap(), b"pending zone code\n");
    assert_eq!(fs::read(g.h.f.zone.join("sub/README.md")).unwrap(), b"independent documentation\n");
}
