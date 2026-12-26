use super::{OwnDir, Shape};
use std::{any::TypeId, collections::BTreeMap, fs, path::{Path, PathBuf}, sync::{Mutex, OnceLock}};
use testkit::{raw_git, RawGitOpts};

static TEMPLATES: Mutex<BTreeMap<TypeId, &'static OnceLock<Snapshot>>> = Mutex::new(BTreeMap::new());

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

pub fn fixture_template<S: Shape>() -> S::Built {
    let cell = {
        let mut templates = TEMPLATES.lock().unwrap();
        let cell: &&'static OnceLock<Snapshot> = templates.entry(TypeId::of::<S>()).or_insert_with(|| Box::leak(Box::new(OnceLock::new())));
        *cell
    };
    let template = cell.get_or_init(|| {
        let source = S::fresh();
        let root = S::root(&source);
        let locks = root.join(S::MAIN).join(".git/wuji/locks");
        if locks.try_exists().unwrap() {
            assert!(fs::read_dir(&locks).unwrap().next().is_none(), "busy fixture: {locks:?}");
        }
        let mut snapshot = Snapshot { root: root.to_owned(), entries: Vec::new() };
        capture(root, &mut snapshot);
        let probe = copy_repo(&snapshot, S::MAIN);
        scan(&probe.0, root.to_str().unwrap());
        snapshot
    });
    S::open(copy_repo(template, S::MAIN))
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

fn copy_repo(snapshot: &Snapshot, main: &str) -> OwnDir {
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
    relink(&snapshot.root, &owned.0, main);
    owned
}

fn relink(old: &Path, new: &Path, main: &str) {
    let main = new.join(main);
    let worktrees = main.join(".git/worktrees");
    let admins: Vec<PathBuf> = if worktrees.try_exists().unwrap() {
        fs::read_dir(worktrees).unwrap().map(|entry| entry.unwrap().path()).collect()
    } else {
        Vec::new()
    };
    let mut args = vec![PathBuf::from("worktree"), PathBuf::from("repair")];
    let mut links = Vec::new();
    for admin in admins {
        let target = fs::read_to_string(admin.join("gitdir")).unwrap();
        let dotgit = new.join(Path::new(target.trim_end()).strip_prefix(old).unwrap());
        fs::write(&dotgit, format!("gitdir: {}\n", admin.display())).unwrap();
        args.push(dotgit.parent().unwrap().to_owned());
        links.push((admin, dotgit));
    }
    let opts = RawGitOpts::default();
    if !links.is_empty() { raw_git(&main, &args, &opts); }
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
