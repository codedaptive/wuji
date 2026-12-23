use super::waitid_args::WaitidArgs;

const P_PID: u32 = 1;
const WNOHANG: i32 = 1;
const WEXITED: i32 = 4;
const WNOWAIT_LINUX: i32 = 0x0100_0000;
const WNOWAIT_MACOS: i32 = 0x20;

pub(crate) fn peek_exit_call(os: &str) -> Option<WaitidArgs> {
    let wnowait = match os {
        "linux" => WNOWAIT_LINUX,
        "macos" => WNOWAIT_MACOS,
        _ => return None,
    };
    Some(WaitidArgs { idtype: P_PID, options: WEXITED | WNOHANG | wnowait })
}
