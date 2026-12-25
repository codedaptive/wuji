use super::scratch_ref;

#[test]
fn scratch_ref_names_the_run_the_remote_and_the_branch() {
    let rows = [
        (("18c2f-4d2-0", "origin", "develop-3.3.x"), "refs/wuji/release-scratch/18c2f-4d2-0/origin/develop-3.3.x"),
        (("memory-op-2", "backup", "candidate-1.0.x"), "refs/wuji/release-scratch/memory-op-2/backup/candidate-1.0.x"),
    ];
    for ((op_id, remote, branch), want) in rows {
        assert_eq!(scratch_ref(op_id, remote, branch), want, "{op_id} {remote} {branch}");
    }
}
