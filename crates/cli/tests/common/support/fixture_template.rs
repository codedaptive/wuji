use super::{main_config, Fixture, OwnDir};
use gitio::Git;
use std::{fs, path::{Path, PathBuf}, sync::OnceLock};
use testkit::{raw_git, RawGitOpts};
use wuji_api::{GitRefs, GitRepo};

struct Snapshot {
    root: PathBuf,
    entries: Vec<(PathBuf, Entry)>,
}

enum Entry {
    Dir,
    File(Vec<u8>, fs::Permissions),
    #[cfg(unix)]
    Symlink(PathBuf),
}

pub fn fixture_template(shape: &str, fresh: fn() -> Fixture) -> Fixture {
    static FIXTURE: OnceLock<Snapshot> = OnceLock::new();
    static HARNESS: OnceLock<Snapshot> = OnceLock::new();
    static WORLD: OnceLock<Snapshot> = OnceLock::new();
    let cache = match shape {
        "fixture" => &FIXTURE,
        "harness" => &HARNESS,
        "world" => &WORLD,
        _ => panic!("unknown fixture shape: {shape}"),
    };
    let template = cache.get_or_init(|| {
        let source = fresh();
        let locks = source.common.join("wuji/locks");
        if locks.try_exists().unwrap() {
            assert!(fs::read_dir(&locks).unwrap().next().is_none(), "busy fixture: {locks:?}");
        }
        let mut snapshot = Snapshot { root: source.root.clone(), entries: Vec::new() };
        capture(&source.root, &mut snapshot);
        let probe = copy_repo(&snapshot);
        scan(&probe.0, source.root.to_str().unwrap());
        snapshot
    });
    let owned = copy_repo(template);
    let root = owned.0.clone();
    let git = Git::new(root.join("main"));
    Fixture {
        common: git.common_dir().unwrap(), base: git.read_ref("refs/heads/main").unwrap().unwrap(),
        request: root.join("request"), zone: root.join("zone"), init_args: main_config(),
        root, git, _owned: owned, tmp: OwnDir::new(),
    }
}

fn capture(dir: &Path, snapshot: &mut Snapshot) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let relative = path.strip_prefix(&snapshot.root).unwrap().to_owned();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            snapshot.entries.push((relative, Entry::Dir));
            capture(&path, snapshot);
            continue;
        }
        if kind.is_file() {
            let file = Entry::File(fs::read(path).unwrap(), entry.metadata().unwrap().permissions());
            snapshot.entries.push((relative, file));
            continue;
        }
        #[cfg(unix)]
        if kind.is_symlink() {
            snapshot.entries.push((relative, Entry::Symlink(fs::read_link(path).unwrap())));
            continue;
        }
        panic!("unsupported fixture entry: {path:?}");
    }
}

fn scan(dir: &Path, old: &str) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            if entry.file_name() != "objects" { scan(&path, old); }
            continue;
        }
        let bytes = if kind.is_symlink() {
            fs::read_link(&path).unwrap().as_os_str().as_encoded_bytes().to_vec()
        } else {
            fs::read(&path).unwrap()
        };
        let text = String::from_utf8_lossy(&bytes);
        let stray = text.match_indices(old).any(|(at, _)| !text[at + old.len()..].starts_with(|c: char| c.is_ascii_digit()));
        assert!(!stray, "{path:?} contains {old}");
    }
}

fn copy_repo(snapshot: &Snapshot) -> OwnDir {
    let owned = OwnDir::new();
    for (relative, entry) in &snapshot.entries {
        let dest = owned.0.join(relative);
        match entry {
            Entry::Dir => fs::create_dir(dest).unwrap(),
            Entry::File(bytes, permissions) => {
                fs::write(&dest, bytes).unwrap();
                fs::set_permissions(dest, permissions.clone()).unwrap();
            }
            #[cfg(unix)]
            Entry::Symlink(target) => std::os::unix::fs::symlink(target, dest).unwrap(),
        }
    }
    relink(&snapshot.root, &owned.0);
    owned
}

fn relink(old: &Path, new: &Path) {
    let main = new.join("main");
    let mut args = vec![PathBuf::from("worktree"), PathBuf::from("repair")];
    let mut links = Vec::new();
    for entry in fs::read_dir(main.join(".git/worktrees")).unwrap() {
        let admin = entry.unwrap().path();
        let target = fs::read_to_string(admin.join("gitdir")).unwrap();
        let dotgit = new.join(Path::new(target.trim_end()).strip_prefix(old).unwrap());
        fs::write(&dotgit, format!("gitdir: {}\n", admin.display())).unwrap();
        args.push(dotgit.parent().unwrap().to_owned());
        links.push((admin, dotgit));
    }
    let opts = RawGitOpts::default();
    raw_git(&main, &args, &opts);
    for (admin, dotgit) in links {
        let target = fs::read_to_string(admin.join("gitdir")).unwrap();
        assert_eq!(Path::new(target.trim_end()), dotgit);
        let back = fs::read_to_string(dotgit).unwrap();
        assert_eq!(Path::new(back.trim_end().strip_prefix("gitdir: ").unwrap()), admin);
    }
    let remotes = raw_git(&main, &["remote"], &opts);
    for name in std::str::from_utf8(&remotes.stdout).unwrap().lines() {
        let url = raw_git(&main, &["remote", "get-url", name], &opts);
        let path = Path::new(std::str::from_utf8(&url.stdout).unwrap().trim_end());
        if let Ok(relative) = path.strip_prefix(old) {
            raw_git(&main, &["remote", "set-url", name, new.join(relative).to_str().unwrap()], &opts);
        }
    }
}
