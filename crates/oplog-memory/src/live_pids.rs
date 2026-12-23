use wuji_api::PidProbe;

pub(crate) struct LivePids;

impl PidProbe for LivePids {
    fn pid_alive(&self, _: u32) -> bool {
        true
    }
}
