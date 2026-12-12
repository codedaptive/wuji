use super::UninitFinding;

pub fn unreachable_folder(path: &std::path::Path, why: &str) -> UninitFinding {
    let name = path.display().to_string();
    UninitFinding {
        check: 1,
        line: format!("{name} cannot be reached: {why}"),
        next: format!("make {name} reachable again (mount its volume), then ccwuji uninit again"),
        name,
    }
}
