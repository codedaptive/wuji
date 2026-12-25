use wuji_types::sparse_paths;

pub(crate) fn checkout_need_paths(raw: &[String]) -> Vec<String> {
    let mut clean = Vec::new();
    for path in raw.iter().filter_map(|path| sparse_paths(std::slice::from_ref(path), &[]).ok()).flatten() {
        if !clean.contains(&path) {
            clean.push(path);
        }
    }
    clean
}
