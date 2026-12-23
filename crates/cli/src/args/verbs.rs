use super::{
    LockNeed, VerbKind, VerbSpec, ABSORB_SPEC, AFTER_PUBLISH_SPEC, BACKUP_SPEC, BACK_OUT_SPEC, BISECT_SPEC,
    COMMIT_FILES_SPEC, DISK_SPEC, EVIDENCE_SPEC, FOLDER_SPEC, HELP_SPEC, INSTALL_SPEC, JOIN_SPEC, OVERLAP_SPEC,
    PROMOTE_SPEC, PUBLISH_HOTFIX_SPEC, RESTORE_BACKUP_SPEC, SNAPSHOT_SPEC, SWEEP_SPEC, UNDO_SPEC, UNINIT_SPEC,
    UNINSTALL_SPEC, WITHDRAW_SPEC,
    ZONE_SPEC,
};

pub const VERBS: &[VerbSpec] = &[
    ABSORB_SPEC,
    AFTER_PUBLISH_SPEC,
    BACK_OUT_SPEC,
    BACKUP_SPEC,
    BISECT_SPEC,
    COMMIT_FILES_SPEC,
    DISK_SPEC,
    EVIDENCE_SPEC,
    FOLDER_SPEC,
    VerbSpec {
        name: "guard",
        kind: VerbKind::Harness,
        lock: LockNeed::Land,
        needs_config: true,
        usage: "ccwuji guard (install [--chain <hooks folder>] [--protect <branch>]... [--protect-none] | status) \
                --actor <name> [--key <operation key>] [--json]",
    },
    VerbSpec {
        name: "guard-hook",
        kind: VerbKind::Hook,
        lock: LockNeed::NoLock,
        needs_config: false,
        usage: "ccwuji guard-hook (reference-transaction <state> | pre-push <remote> <url>)",
    },
    HELP_SPEC,
    VerbSpec {
        name: "init",
        kind: VerbKind::Harness,
        lock: LockNeed::NoLock,
        needs_config: false,
        usage: "ccwuji init --actor <name> --origin <branch> --integration <branch> --remote <name> \
                [--zone <zone>=[<path>[,<path>...]]]... [--root-file <path>]... [--build-dir <path>]... \
                [--cap-bytes <n>] [--floor-bytes <n>] [--formatter <word>]... [--formatter-timeout <seconds>] \
                [--require-land <name>[|<name>...]]... [--require-publish <name>[|<name>...]]... \
                [--require-hotfix <name>[|<name>...]]... \
                [--require-none] [--save-refuse <pattern>]... [--save-refuse-none] \
                [--receipts <pattern>]... [--receipts-none] [--moot | --moot-off] [--replace] [--json]",
    },
    INSTALL_SPEC,
    JOIN_SPEC,
    VerbSpec {
        name: "land",
        kind: VerbKind::Harness,
        lock: LockNeed::Land,
        needs_config: true,
        usage: "ccwuji land <commit> [--resolution <commit>] --actor <name> [--key <operation key>] [--json]",
    },
    VerbSpec {
        name: "log",
        kind: VerbKind::ReadOnly,
        lock: LockNeed::NoLock,
        needs_config: true,
        usage: "ccwuji log [--ref <full ref name>] [--actor <name>] [--key <operation key>] [--json]",
    },
    VerbSpec {
        name: "need",
        kind: VerbKind::Agent,
        lock: LockNeed::Join,
        needs_config: true,
        usage: "ccwuji need <path>... [--key <key>] [--json]",
    },
    OVERLAP_SPEC,
    PROMOTE_SPEC,
    VerbSpec {
        name: "publish",
        kind: VerbKind::Harness,
        lock: LockNeed::Land,
        needs_config: true,
        usage: "ccwuji publish [--no-push] [--catch-up] --actor <name> [--key <operation key>] [--json]",
    },
    PUBLISH_HOTFIX_SPEC,
    VerbSpec {
        name: "rereview",
        kind: VerbKind::Harness,
        lock: LockNeed::Land,
        needs_config: true,
        usage: "ccwuji rereview <reviewed commit> <new commit> --actor <name> [--key <operation key>] [--json]",
    },
    VerbSpec {
        name: "resolve",
        kind: VerbKind::Agent,
        lock: LockNeed::Join,
        needs_config: true,
        // Two forms, split one line each by split_usage_forms: the request folder's, then the zone folder's,
        // which requires --actor (SPEC-cli 01, 03); actor_for gives the zone form, the last, as its usage next in a
        // zone folder.
        usage: "ccwuji resolve ([--key <operation key>] [--json] | --actor <name> [--key <operation key>] [--json])",
    },
    VerbSpec {
        name: "restore",
        kind: VerbKind::Harness,
        lock: LockNeed::FromRefs,
        needs_config: true,
        usage: "ccwuji restore <op id> <full ref name>... --actor <name> [--key <operation key>] [--json]",
    },
    RESTORE_BACKUP_SPEC,
    VerbSpec {
        name: "save",
        kind: VerbKind::Agent,
        lock: LockNeed::Join,
        needs_config: true,
        usage: "ccwuji save \"<sentence>\" [--path <path>]... [--key <key>] [--json]",
    },
    SNAPSHOT_SPEC,
    VerbSpec {
        name: "squash",
        kind: VerbKind::Harness,
        lock: LockNeed::Land,
        needs_config: true,
        usage: "ccwuji squash <zone> [--fix <request> | --without <request>... | --only <request>] [--message <text>] --actor <name> [--key <operation key>] [--json]",
    },
    VerbSpec {
        name: "stats",
        kind: VerbKind::ReadOnly,
        lock: LockNeed::NoLock,
        needs_config: false,
        usage: "ccwuji stats [--zone <zone>] [--since <when>] [--json]",
    },
    VerbSpec {
        name: "status",
        kind: VerbKind::Agent,
        lock: LockNeed::NoLock,
        needs_config: true,
        usage: "ccwuji status [--json]",
    },
    SWEEP_SPEC,
    UNDO_SPEC,
    UNINIT_SPEC,
    UNINSTALL_SPEC,
    WITHDRAW_SPEC,
    VerbSpec {
        name: "would-merge",
        kind: VerbKind::Harness,
        lock: LockNeed::Land,
        needs_config: true,
        usage: "ccwuji would-merge <commit or change ID> [--with <commit or change ID>]... --actor <name> \
                [--key <operation key>] [--json]",
    },
    ZONE_SPEC,
];
