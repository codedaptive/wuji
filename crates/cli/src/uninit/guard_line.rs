use std::path::Path;

use wuji_types::GuardRemoved;

pub fn guard_line(removed: &GuardRemoved, common: &Path) -> Option<String> {
    if let Some(shared) = &removed.shared {
        let setting = &shared.setting;
        let source = format!(
            "the hooks folder core.hooksPath sets in your {} config ({})",
            setting.scope.word(), setting.origin.display()
        );
        let folder = setting.folder.display();
        if shared.hooks.is_empty() {
            return Some(format!("{source} is {folder}; Wuji's hooks are not in it"));
        }
        return Some(format!(
            "Wuji's hooks stay in {folder}, {source}: delete Wuji's two hooks there only once no other guarded \
             repository uses them; until then they refuse every ref update in this repository, so give it a hooks \
             folder of its own: git config core.hooksPath {}",
            common.join("hooks").display()
        ));
    }
    let chain = removed.chain.as_ref().map(|path| {
        format!("your own hooks are in {path}: git config core.hooksPath {path}")
    });
    match (&removed.hooks_path, chain) {
        (Some(h), Some(own)) => Some(format!("core.hooksPath stays {}; {own}", h.value)),
        (Some(h), None) => Some(format!("core.hooksPath stays {}", h.value)),
        (None, own) => own,
    }
}
