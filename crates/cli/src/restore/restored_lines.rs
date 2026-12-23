use std::path::PathBuf;

pub(crate) fn restored_lines(op_id: &str, moved: &[PathBuf]) -> Vec<String> {
    let mut lines = vec![format!("the refs are restored as of op {op_id}")];
    lines.extend(moved.iter().map(|path| format!("moved the folder {} to its ref's restored value", path.display())));
    lines
}
