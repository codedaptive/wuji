pub fn is_wuji_ref(full_ref: &str) -> bool {
    ["refs/heads/zone/", "refs/heads/req/", "refs/heads/try/", "refs/wuji/"]
        .iter()
        .any(|prefix| full_ref.starts_with(prefix))
}
