use std::path::Path;

pub fn install_stub(common: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let hook = common.join("hooks/reference-transaction");
    std::fs::write(&hook, r##"#!/bin/sh
if [ "$1" = prepared ]; then
  while read -r old new ref; do
    case "$ref" in
      refs/heads/main|refs/wuji/evidence/*)
        test -n "$WUJI_OP" && grep -F -q "\"op_id\":\"$WUJI_OP\"" "$GIT_DIR/wuji/oplog.jsonl" || exit 1
        ;;
    esac
  done
fi
exit 0
"##).unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
}
