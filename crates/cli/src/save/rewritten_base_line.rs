use std::path::Path;

use wuji_types::Oid;

pub(crate) fn rewritten_base_line(folder: &Path, base: &Oid) -> String {
    format!("the folder record of {} was rewritten to base {base}", folder.display())
}
