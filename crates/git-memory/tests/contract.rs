// codechi:test zut
use git_memory::GitMemory;

fn top() -> &'static str {
    if cfg!(windows) { r"C:\git-memory\repo" } else { "/git-memory/repo" }
}

fn fresh() -> (GitMemory, ()) {
    (GitMemory::new(top()), ())
}

fn pair() -> (GitMemory, GitMemory, String, ()) {
    let local = GitMemory::new(top());
    let remote = GitMemory::new(format!("{}-remote", top()));
    local.add_remote("origin", &remote);
    (local, remote, "origin".into(), ())
}

wuji_api::contract_cases!(remote, pair);
wuji_api::contract_cases!(repo, fresh);
wuji_api::contract_cases!(refs, fresh);
wuji_api::contract_cases!(objects, fresh);
wuji_api::contract_cases!(history, fresh);
