// codechi:test zit
use gitio::Git;
use std::fs;
use testkit::TestRepo;

fn fresh() -> (Git, TestRepo) {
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

wuji_api::contract_cases!(repo, fresh);
wuji_api::contract_cases!(refs, fresh);
wuji_api::contract_cases!(objects, fresh);
wuji_api::contract_cases!(history, fresh);
wuji_api::contract_cases!(remote, pair);
wuji_api::contract_cases!(folder, writable);
