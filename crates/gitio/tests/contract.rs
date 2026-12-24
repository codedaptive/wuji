// codechi:test zit
use gitio::Git;
use std::fs;
use std::path::Path;
use std::sync::Once;
use testkit::TestRepo;

fn isolate_git_config() {
    static ENV: Once = Once::new();
    ENV.call_once(|| {
        std::env::set_var("GIT_CONFIG_GLOBAL", "/dev/null");
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    });
}

fn fresh() -> (Git, TestRepo) {
    isolate_git_config();
    let repo = TestRepo::new().unwrap();
    (Git::new(&repo.path), repo)
}

fn pair() -> (Git, Git, String, (TestRepo, TestRepo)) {
    let (local, first) = fresh();
    let (remote, second) = fresh();
    (local, remote, second.path.to_str().unwrap().to_owned(), (first, second))
}

fn writable() -> (Git, TestRepo, impl Fn(&str, &[u8])) {
    let (git, repo) = fresh();
    let top = repo.path.clone();
    (git, repo, move |path, bytes| {
        let file = top.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, bytes).unwrap();
    })
}

#[cfg(unix)]
fn link_folder(_: &TestRepo, target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

fn gone_folder(_: &TestRepo, path: &Path) {
    fs::remove_dir_all(path).unwrap();
}

wuji_api::contract_cases!(repo, fresh);
wuji_api::contract_cases!(refs, fresh);
wuji_api::contract_cases!(objects, fresh);
wuji_api::contract_cases!(history, fresh);
wuji_api::contract_cases!(remote, pair);
wuji_api::contract_cases!(folder, writable, gone_folder, link_folder);
