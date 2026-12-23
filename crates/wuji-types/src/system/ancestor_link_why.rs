use std::path::Path;

pub fn ancestor_link_why(dir: &str, side: &str, link: &Path) -> String {
    format!("the {side} \"{}\", an ancestor of build dir \"{dir}\", is a symlink; nothing copied", link.display())
}
