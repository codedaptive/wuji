use wuji_types::Oid;

pub(crate) fn merge_tree_args(
    attr_source: &Oid,
    merge_base: Option<&Oid>,
    ours: &Oid,
    theirs: &Oid,
) -> Vec<String> {
    let mut args = vec![format!("--attr-source={}", attr_source.as_str())];
    args.extend(["merge-tree", "--write-tree", "-z", "--name-only"].map(String::from));
    args.extend(merge_base.map(|base| format!("--merge-base={}", base.as_str())));
    args.extend([ours, theirs].map(|side| side.as_str().to_string()));
    args
}
