// codechi:test zit
use super::{folder_sub_verb, FolderSub};

#[test]
fn folder_sub_verb_cases() {
    let rows: Vec<(&[&str], Result<FolderSub, &str>)> = vec![
        (&["new"], Ok(FolderSub::New)),
        (&["zone"], Ok(FolderSub::Zone)),
        (&["restart"], Ok(FolderSub::Restart)),
        (&["request"], Ok(FolderSub::Request)),
        (&["remove"], Ok(FolderSub::Remove)),
        (&["refresh"], Ok(FolderSub::Refresh)),
        (&["attempts"], Ok(FolderSub::Attempts)),
        (&["keep"], Ok(FolderSub::Keep)),
        (&["drop"], Ok(FolderSub::Drop)),
        (&["release"], Ok(FolderSub::Release)),
        (&["widen"], Ok(FolderSub::Widen)),
        (&["narrow"], Ok(FolderSub::Narrow)),
        (&["drop", "extra"], Ok(FolderSub::Drop)),
        (
            &[],
            Err("folder needs a sub-verb: new, zone, restart, request, remove, refresh, attempts, keep, drop, release, widen or narrow"),
        ),
        (&["move", "/w/a"], Err("unknown folder sub-verb \"move\"")),
    ];
    for (words, expected) in rows {
        let actual = folder_sub_verb(&words.iter().map(ToString::to_string).collect::<Vec<_>>());
        assert_eq!(actual, expected.map_err(str::to_string), "{words:?}");
    }
}
