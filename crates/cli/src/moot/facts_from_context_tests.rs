// codechi:test rit
//! facts_from_context: repo and folder from the folder read, zone and request from its record else the verb's
//! arguments, the actor, and the config's moot.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use wuji_types::{FolderKind, FolderRecord, ListedRecord, Oid};

use super::{facts_from_context, MootFacts};
use crate::args::ParsedArgs;
use verbs::args::find_verb;
use verbs::config::Config;
use verbs::context::FolderContext;
use crate::shell::ShellContext;

fn config(moot: Option<bool>) -> Config {
    Config {
        origin_branch: Some("main".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::new(),
        root_files: Vec::new(),
        build_dirs: Vec::new(),
        cap_bytes: 5_242_880,
        floor_bytes: 0,
        formatter: None,
        evidence: None,
        hotfix: None,
        save_refuse: None,
        receipts: None,
        moot,
        join_wait_seconds: None,
        checkpoint_remote: None,
        merge: Default::default(),
    }
}

fn folder(kind: FolderKind, zone: &str, request: Option<&str>) -> FolderContext {
    FolderContext {
        toplevel: PathBuf::from("/w/top"),
        git_dir: PathBuf::from("/r/.git/worktrees/top"),
        common: PathBuf::from("/r/.git"),
        record: ListedRecord::Folder(FolderRecord {
            kind,
            zone: zone.to_string(),
            request: request.map(str::to_string),
            base: Oid::parse(&"a".repeat(40)).expect("a valid oid"),
            work_order_paths: Vec::new(),
            needed_paths: Vec::new(),
            parent: None,
        }),
    }
}

fn facts(folder: bool, zone: Option<&str>, request: Option<&str>, config_moot: Option<bool>) -> MootFacts {
    MootFacts {
        repo: folder.then(|| PathBuf::from("/r/.git")),
        folder: folder.then(|| PathBuf::from("/w/top")),
        zone: zone.map(str::to_string),
        request: request.map(str::to_string),
        actor: "h".to_string(),
        config_moot,
    }
}

/// (verb, rest, folder, config, facts)
type Row = (&'static str, &'static [&'static str], Option<FolderContext>, Option<Config>, MootFacts);

#[test]
fn facts_from_the_folder_record_else_the_arguments() {
    let rows: [Row; 6] = [
        (
            "join",
            &[],
            Some(folder(FolderKind::Request, "core", Some("fix-1"))),
            Some(config(Some(true))),
            facts(true, Some("core"), Some("fix-1"), Some(true)),
        ),
        (
            "squash",
            &["web", "--fix", "fix-2"],
            Some(folder(FolderKind::Zone, "core", None)),
            Some(config(None)),
            facts(true, Some("core"), Some("fix-2"), Some(false)),
        ),
        (
            "squash",
            &["web", "--fix", "fix-2"],
            None,
            Some(config(Some(false))),
            facts(false, Some("web"), Some("fix-2"), Some(false)),
        ),
        ("overlap", &["api"], None, Some(config(Some(true))), facts(false, Some("api"), None, Some(true))),
        ("stats", &["--zone", "web"], None, None, facts(false, Some("web"), None, None)),
        ("status", &[], None, None, facts(false, None, None, None)),
    ];
    for (verb, rest, folder, config, expected) in rows {
        let context = ShellContext {
            args: ParsedArgs {
                verb: find_verb(verb).expect("a verb"),
                rest: rest.iter().map(ToString::to_string).collect(),
                dash_dash: None,
                json: false,
                key: None,
                actor: Some("h".to_string()),
            },
            actor: "h".to_string(),
            folder,
            config,
            protected: Vec::new(),
            folders_wait: Duration::ZERO,
        };
        assert_eq!(facts_from_context(&context), expected, "{verb} {rest:?}");
    }
}
