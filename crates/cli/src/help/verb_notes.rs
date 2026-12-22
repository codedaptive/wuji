//! verb_notes: the lines a verb's help adds after its row's line, for what its usage cannot say.

pub fn verb_notes(name: &str) -> &'static [&'static str] {
    match name {
        "folder" => &[
            "restart <zone> --start <commit>: keeps the old tip under refs/wuji/dropped/zone/ and resets the zone \
             branch, base and folder to a commit on the configured origin branch. Requires a clean zone folder and \
             no open request or attempt folders",
            "refresh <zone folder path>: sets the zone folder's paths to the zone's paths and root files in the \
             config and brings the folder to the zone branch's tip, so a zone's tests can run between publishes",
            "request --with <zone>|<zone>/<request>|<zone>@<commit> merges partners in order. Use a zone tip, \
             a request branch tip (falls back to the zone if the branch is gone), or a commit reachable from the \
             zone or one of its request branches. Receipt conflicts keep the requesting zone's version. \
             merge.union_tables combines configured TOML tables by id. Other conflicts refuse the cut. \
             ccwuji join gives the zone only the request's own commits",
        ],
        "squash" => &[
            "--message <text>: your subject and body lead the squash's message; Wuji adds its request lines and \
             trailers after it, so the text carries no trailers",
            "two shapes read back wrong: a last paragraph of only \"- x: y\" lines is read as request lines, and a \
             subject shaped \"<x>: <n> requests\" is counted as Wuji's",
            "--fix <request>: folds a fix that has joined the zone into the squash that is out, made again from its \
             own source with the same change ID; no approval carries over (ccwuji rereview, then ccwuji evidence add)",
            "--without <request>...: squashes the zone's work less the named requests, held back while they wait on \
             another zone; give --without once per request",
            "--only <request>: squashes one request's work alone onto origin at \
             refs/wuji/request-squash/<zone>/<request>, to land without the zone's squash; the zone and its squash \
             stay as they are; ccwuji withdraw <zone> --only <request> withdraws it",
        ],
        "publish" => &[
            "--no-push: the local origin branch only; nothing is pushed, the remote is not read and nothing is \
             fetched; JSON pushed is true only when an earlier publish of this landing already pushed it",
            "--catch-up: when the remote's origin branch is behind the local origin branch (it holds commits never \
             pushed), push them with this batch, leasing at the remote's value; a remote that has moved apart is \
             still refused",
        ],
        "would-merge" => &[
            "--with <commit or change ID>: each further squash, in the order given, merges onto the result of the \
             one before, as successive lands would; a conflict names its step (1 is the first squash) and its files; \
             no ref moves",
        ],
        "commit-files" => &[
            "in a zone folder at its zone's tip: one commit of the named paths on zone/<zone>, under join-<zone>, \
             refused while the folder's index holds staged changes, except a stopped run's own paths, which answer \
             same with next git restore --staged (unstaged edits are left alone); in the integration folder after \
             ccwuji land: one commit on integration inside the landing, under land; refused in a request or attempt \
             folder (ccwuji save)",
            "--message <text>: the commit's message; without it, the message names the paths; the folder's other \
             changes are left as they are",
        ],
        _ => &[],
    }
}
