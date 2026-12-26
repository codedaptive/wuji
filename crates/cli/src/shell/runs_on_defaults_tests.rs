// codechi:test zut
use std::path::Path;

use verbs::context::{ContextError, FolderContext};
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid};

use super::runs_on_defaults;
use crate::args::parse_args;

fn read_folder(path: &Path) -> Result<FolderContext, ContextError> {
    let base = Oid::parse(&"a".repeat(40)).unwrap();
    let record = if path == Path::new("/repo/work") {
        ListedRecord::Checkout(CheckoutRecord {
            branch: "refs/heads/work".into(),
            parent: "refs/heads/main".into(),
            base,
            paths: vec!["src".into()],
            actor: "ops".into(),
        })
    } else if path == Path::new("/repo/request") {
        ListedRecord::Folder(FolderRecord {
            kind: FolderKind::Request,
            zone: "core".into(),
            request: Some("fix".into()),
            base,
            work_order_paths: Vec::new(),
            needed_paths: Vec::new(),
            parent: None,
        })
    } else {
        return Err(ContextError::NotAFolder { toplevel: path.into() });
    };
    Ok(FolderContext { toplevel: path.into(), git_dir: path.join(".git"), common: "/repo/.git".into(), record })
}

#[test]
fn runs_on_defaults_cases() {
    let repo = Path::new("/repo");
    let work = Path::new("/repo/work");
    let request = Path::new("/repo/request");
    for (command, cwd, folder, expected) in [
        ("status", work, Some(read_folder(work).unwrap()), true),
        ("status", request, Some(read_folder(request).unwrap()), false),
        ("status", repo, None, false),
        ("snapshot", work, None, true),
        ("folder new fresh --parent main --branch fresh --paths src", repo, None, true),
        ("folder remove work", repo, None, true),
        ("folder remove request", repo, None, false),
        ("folder remove missing", repo, None, false),
        ("folder widen work src", repo, None, true),
        ("folder narrow work", repo, None, true),
        ("folder zone core work", repo, None, false),
        ("land abc --actor t", work, Some(read_folder(work).unwrap()), false),
        ("publish --actor t", work, None, false),
        ("guard status --actor t", work, Some(read_folder(work).unwrap()), false),
        ("save x", work, Some(read_folder(work).unwrap()), true),
        ("push main", repo, None, true),
        ("push main", work, Some(read_folder(work).unwrap()), true),
        ("push main", request, Some(read_folder(request).unwrap()), true),
    ] {
        let argv: Vec<String> = command.split_whitespace().map(str::to_owned).collect();
        let args = parse_args(&argv).unwrap();
        let read = |path: &Path| {
            assert!(path != cwd || folder.is_none(), "{command} reread {cwd:?}");
            read_folder(path)
        };
        assert_eq!(runs_on_defaults(&args, folder.as_ref(), cwd, &read), expected, "{command} in {cwd:?}");
    }
}
