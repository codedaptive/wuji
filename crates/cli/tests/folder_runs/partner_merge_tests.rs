// codechi:test rit
use crate::{json, support::{fixture_partners::Partners, raw, ZONE}};

#[test]
fn request_sides_receipts_and_configured_table_union() {
    use std::fs;
    let f = Partners::new();
    const WEB: &str = "refs/heads/zone/web";
    const REQ: &str = "refs/heads/req/web/placement";
    const RECEIPT: &str = "validation/jin/lab/unit.json";
    const BASE: &str = "# checks\n[[check]]\nid = 'base'\nrun = 'common'\n";
    const CORE: &str = "[[check]]\nid = 'core'\nrun = 'ours'\n";
    const PARTNER: &str = "[[check]]\nid = 'web'\nrun = 'theirs'\n";
    let config = f.git.common_dir().unwrap().join("wuji");
    let json_path = config.join("config.json");
    let json = fs::read_to_string(&json_path).unwrap();
    fs::write(&json_path, format!("{},\"receipts\":[\"validation/jin/**\"]}}", json.trim_end().strip_suffix('}').unwrap())).unwrap();
    fs::write(config.join("config.toml"), "[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n").unwrap();
    let common = f.advance(ZONE, &[("jin.toml", BASE.as_bytes()), (RECEIPT, b"common")]);
    raw(&f.git, &["update-ref", WEB, common.as_str()]);
    let core = f.advance(ZONE, &[("jin.toml", format!("{BASE}{CORE}").as_bytes()), (RECEIPT, b"core")]);
    let approved = f.advance(WEB, &[("jin.toml", format!("{BASE}{PARTNER}").as_bytes()), (RECEIPT, b"web")]);
    let folder = f.repo.path.join("placement");
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "request", "web", "placement",
        folder.to_str().unwrap(), "--paths", "web"]), "folder", 0, "made");
    crate::support::write(&folder, "web/placement", b"placement");
    json::check(f.command(&folder, &["--json", "save", "placement"]), "save", 0, "saved");
    let named = f.tip(REQ);
    let cut = |request: &str, partner: &str| {
        let path = f.repo.path.join(request);
        f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "request", "core", request,
            path.to_str().unwrap(), "--paths", "src/core", "web", "validation", "jin.toml", "--with", partner])
    };
    let verify = |request: &str, partner: &str, tip: &gitio::Oid| {
        let report = json::check(cut(request, partner), "folder", 0, "made");
        assert_eq!(report.strings("settled"), &[RECEIPT]);
        let base = f.tip(&format!("refs/heads/req/core/{request}"));
        assert_eq!(f.git.commit_info(&base).unwrap().parents, [core.clone(), tip.clone()]);
        let path = f.repo.path.join(request);
        assert_eq!(fs::read(path.join(RECEIPT)).unwrap(), b"core");
        assert_eq!(fs::read_to_string(path.join("jin.toml")).unwrap(), format!("{BASE}{CORE}{PARTNER}"));
        assert_eq!(path.join("web/placement").exists(), tip == &named);
        assert!(!path.join("web/later").exists());
    };
    verify("reqpin", &format!("web@{named}"), &named);
    raw(&f.git, &["update-ref", WEB, named.as_str()]);
    f.advance(WEB, &[("web/later", b"only on the moving zone")]);
    verify("byname", "web/placement", &named);
    verify("approved", &format!("web@{approved}"), &approved);
    json::check(cut("unrelated", &format!("web@{core}")), "folder", 3, "refused");
    assert!(!f.repo.path.join("unrelated").exists());
    let other = CORE.replace("ours", "a different command");
    f.advance(WEB, &[("jin.toml", format!("{BASE}{other}").as_bytes())]);
    let refused = json::check(cut("conflict", "web"), "folder", 3, "refused");
    assert_eq!(refused.strings("files"), &["jin.toml"]);
    assert!(refused.lines().contains("id \"core\""), "{}", refused.lines());
    assert_eq!(f.git.read_ref("refs/heads/req/core/conflict").unwrap(), None);
    assert!(!f.repo.path.join("conflict").exists());

    // A normal join takes the same configured merge path with an explicit replay base.
    json::check(f.cut(&["jin.toml"]), "folder", 0, "made");
    let own = "[[check]]\nid = 'request'\n";
    f.commit_request("jin.toml", format!("{BASE}{CORE}{own}").as_bytes());
    f.advance(ZONE, &[("jin.toml", format!("{BASE}{CORE}{PARTNER}").as_bytes())]);
    json::check(f.app("join"), "join", 0, "rebased");
    assert_eq!(fs::read_to_string(f.request.join("jin.toml")).unwrap(), format!("{BASE}{CORE}{PARTNER}{own}"));
}
