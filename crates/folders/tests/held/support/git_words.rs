pub const GIT_WORDS: &[u8] = br#"git_word() {
  gw_want=$1
  shift
  gw_seen=0
  while [ "$#" -gt 0 ]; do
    case $1 in
      -C|-c|--git-dir|--work-tree)
        if [ "$gw_seen" -eq 0 ]; then
          [ "$#" -ge 2 ] || return 0
          shift 2
          continue
        fi
        shift
        continue
        ;;
      -*)
        shift
        continue
        ;;
    esac
    gw_seen=$((gw_seen + 1))
    if [ "$gw_seen" -eq "$gw_want" ]; then
      printf '%s\n' "$1"
      return 0
    fi
    shift
  done
  return 0
}
"#;
