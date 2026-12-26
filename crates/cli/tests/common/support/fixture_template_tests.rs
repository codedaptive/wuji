use crate::support::{fixture_template, set_identity, write, OwnDir, Shape};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{atomic::{AtomicUsize, Ordering}, Arc, Barrier, Mutex, OnceLock},
};
use testkit::{raw_git, RawGitOpts};

macro_rules! shape {
    ($name:ident, $main:literal, $fresh:expr) => {
        struct $name;
        impl Shape for $name {
            type Built = OwnDir;
            const MAIN: &'static str = $main;
            fn fresh() -> OwnDir { ($fresh)() }
            fn root(built: &OwnDir) -> &Path { &built.0 }
            fn open(copy: OwnDir) -> OwnDir { copy }
        }
    };
}

fn repo(main: &str) -> OwnDir {
    let root = OwnDir::new();
    let path = root.0.join(main);
    fs::create_dir_all(&path).unwrap();
    git(&path, &["init", "-q", "--initial-branch=main"]);
    set_identity(&path);
    write(&path, "base", b"base\n");
    git(&path, &["add", "base"]);
    git(&path, &["commit", "-qm", "base"]);
    root
}

fn git(repo: &Path, args: &[&str]) -> String {
    String::from_utf8(raw_git(repo, args, &RawGitOpts::default()).stdout).unwrap()
}

fn canonical(path: &Path) -> PathBuf {
    wuji_types::git_path(&path.canonicalize().unwrap())
}

fn resolve(base: &Path, text: &str) -> PathBuf {
    let path = Path::new(text.trim_end_matches(['\r', '\n']));
    canonical(&base.join(path))
}

fn with_worktree(main: &str, worktree: &str) -> OwnDir {
    let root = repo(main);
    let path = root.0.join(worktree);
    git(&root.0.join(main), &["worktree", "add", "-q", "-b", "topic", path.to_str().unwrap()]);
    root
}

fn assert_worktree(root: &Path, main: &str, worktree: &str) {
    let main = root.join(main);
    let worktree = root.join(worktree);
    let common = git(&worktree, &["rev-parse", "--git-common-dir"]);
    assert_eq!(resolve(&worktree, &common), canonical(&main.join(".git")));

    let admins: Vec<_> = fs::read_dir(main.join(".git/worktrees"))
        .unwrap().map(|entry| entry.unwrap().path()).collect();
    assert_eq!(admins.len(), 1);
    let gitdir = fs::read_to_string(admins[0].join("gitdir")).unwrap();
    assert_eq!(resolve(&admins[0], &gitdir), canonical(&worktree.join(".git")));

    let listing = git(&main, &["worktree", "list", "--porcelain"]);
    let mut actual: Vec<_> = listing.lines().filter_map(|line| line.strip_prefix("worktree "))
        .map(|path| resolve(&main, path)).collect();
    assert!(actual.iter().all(|path| path.starts_with(canonical(root))));
    actual.sort();
    let mut expected = vec![canonical(&main), canonical(&worktree)];
    expected.sort();
    assert_eq!(actual, expected);
}

static FRESH_COUNT: AtomicUsize = AtomicUsize::new(0);
static SOURCE_ROOT: Mutex<Option<PathBuf>> = Mutex::new(None);
shape!(Counted, "main", || {
    FRESH_COUNT.fetch_add(1, Ordering::SeqCst);
    let root = repo("main");
    *SOURCE_ROOT.lock().unwrap() = Some(root.0.clone());
    root
});

#[test]
fn fresh_once_even_for_parallel_calls_and_source_removed() {
    let barrier = Arc::new(Barrier::new(3));
    let threads: Vec<_> = (0..3).map(|_| {
        let barrier = Arc::clone(&barrier);
        std::thread::spawn(move || {
            barrier.wait();
            let copy = fixture_template::<Counted>();
            assert!(!SOURCE_ROOT.lock().unwrap().as_ref().unwrap().exists());
            copy
        })
    }).collect();
    let copies: Vec<_> = threads.into_iter().map(|thread| thread.join().unwrap()).collect();
    assert_eq!(copies.len(), 3);
    assert_eq!(FRESH_COUNT.load(Ordering::SeqCst), 1);
}

shape!(First, "main", || {
    let root = repo("main");
    write(&root.0, "shape", b"first");
    root
});
shape!(Second, "main", || {
    let root = repo("main");
    write(&root.0, "shape", b"second");
    root
});

#[test]
fn different_shape_types_have_distinct_templates() {
    let first = fixture_template::<First>();
    let second = fixture_template::<Second>();
    assert_eq!(fs::read(first.0.join("shape")).unwrap(), b"first");
    assert_eq!(fs::read(second.0.join("shape")).unwrap(), b"second");
}

shape!(Independent, "main", || repo("main"));

#[test]
fn copies_are_independent_and_removed_on_drop() {
    let first = fixture_template::<Independent>();
    let second = fixture_template::<Independent>();
    assert_ne!(canonical(&first.0), canonical(&second.0));
    write(&first.0, "only-first", b"first");
    assert!(!second.0.join("only-first").exists());
    let path = first.0.clone();
    drop(first);
    assert!(!path.exists());
    assert!(second.0.exists());
}

shape!(MainWorktree, "main", || with_worktree("main", "wt"));

#[test]
fn worktree_relinked_for_each_copy_with_main_subdirectory() {
    let first = fixture_template::<MainWorktree>();
    assert_worktree(&first.0, "main", "wt");
    let second = fixture_template::<MainWorktree>();
    assert_worktree(&second.0, "main", "wt");
    assert_worktree(&first.0, "main", "wt");
}

shape!(RootWorktree, "", || with_worktree("", "request-folder"));

#[test]
fn worktree_relinked_for_each_copy_with_main_at_root() {
    let first = fixture_template::<RootWorktree>();
    assert_worktree(&first.0, "", "request-folder");
    let second = fixture_template::<RootWorktree>();
    assert_worktree(&second.0, "", "request-folder");
    assert_worktree(&first.0, "", "request-folder");
}

shape!(NoWorktrees, "main", || repo("main"));

#[test]
fn repository_without_worktrees_opens_in_copy() {
    let copy = fixture_template::<NoWorktrees>();
    let main = copy.0.join("main");
    assert_eq!(resolve(&main, &git(&main, &["rev-parse", "--show-toplevel"])), canonical(&main));
}

static OUTSIDE: OnceLock<PathBuf> = OnceLock::new();
shape!(Remotes, "main", || {
    let root = repo("main");
    let inside = root.0.join("origin.git");
    fs::create_dir(&inside).unwrap();
    git(&inside, &["init", "-q", "--bare", "--initial-branch=main"]);
    let outside = OUTSIDE.get().unwrap();
    let main = root.0.join("main");
    git(&main, &["remote", "add", "inside", inside.to_str().unwrap()]);
    git(&main, &["remote", "add", "outside", outside.to_str().unwrap()]);
    root
});

#[test]
fn remotes_inside_copy_repoint_and_outside_remains() {
    let outside = OwnDir::new();
    git(&outside.0, &["init", "-q", "--bare", "--initial-branch=main"]);
    OUTSIDE.set(outside.0.clone()).unwrap();
    let copy = fixture_template::<Remotes>();
    let main = copy.0.join("main");
    assert_eq!(resolve(&main, &git(&main, &["remote", "get-url", "inside"])), canonical(&copy.0.join("origin.git")));
    assert_eq!(resolve(&main, &git(&main, &["remote", "get-url", "outside"])), canonical(OUTSIDE.get().unwrap()));
}
