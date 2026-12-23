use gitio::Git;

pub fn guarded_origin(git: &Git, config: &str) {
    let wuji = git.common_dir().unwrap().join("wuji");
    std::fs::create_dir_all(&wuji).unwrap();
    std::fs::write(wuji.join("guard.json"), r#"{"origin_branch":"main","integration_branch":"integration","remote":"origin"}"#).unwrap();
    std::fs::write(wuji.join("config.json"), config).unwrap();
}
