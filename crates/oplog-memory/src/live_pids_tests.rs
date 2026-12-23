// codechi:test zut
use crate::live_pids::LivePids;
use wuji_api::PidProbe;

#[test]
fn pid_alive() {
    for (row, pid) in [("zero", 0), ("one", 1), ("max", u32::MAX)] {
        assert!(LivePids.pid_alive(pid), "{row}");
    }
}
