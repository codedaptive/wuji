// codechi:test rit
use std::path::Path;
use wuji_types::{ConfigScope, ConfigSetting, GuardRemoved, SharedHooksPath, SharedRemoval};
use super::guard_line;

#[test]
fn guard_line_cases() {
    let local = ConfigSetting { value: "/local/hooks".into(), scope: ConfigScope::Local, origin: "/repo/config".into() };
    let shared = SharedHooksPath { value: "/shared".into(), scope: ConfigScope::Global, origin: "/home/config".into(), folder: "/shared".into() };
    let base = GuardRemoved { removed: vec![], chain: None, hooks_path: None, shared: None };
    let rows = [
        (GuardRemoved { shared: Some(SharedRemoval { setting: shared.clone(), hooks: vec!["pre-push".into()] }), ..base.clone() }, Some(format!("Wuji's hooks stay in /shared, the hooks folder core.hooksPath sets in your global config (/home/config): delete Wuji's two hooks there only once no other guarded repository uses them; until then they refuse every ref update in this repository, so give it a hooks folder of its own: git config core.hooksPath {}", Path::new("/repo").join("hooks").display()))),
        (GuardRemoved { shared: Some(SharedRemoval { setting: shared, hooks: vec![] }), ..base.clone() }, Some("the hooks folder core.hooksPath sets in your global config (/home/config) is /shared; Wuji's hooks are not in it".into())),
        (GuardRemoved { hooks_path: Some(local.clone()), ..base.clone() }, Some("core.hooksPath stays /local/hooks".into())),
        (GuardRemoved { hooks_path: Some(local), chain: Some("/chain".into()), ..base.clone() }, Some("core.hooksPath stays /local/hooks; your own hooks are in /chain: git config core.hooksPath /chain".into())),
        (GuardRemoved { chain: Some("/chain".into()), ..base.clone() }, Some("your own hooks are in /chain: git config core.hooksPath /chain".into())),
        (base, None),
    ];
    for (input, expected) in rows {
        assert_eq!(guard_line(&input, Path::new("/repo")), expected, "{input:?}");
    }
}
