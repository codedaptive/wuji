//! ccwuji: the `ccwuji` binary. The body is cli::main_entry, given WUJI_FOLDERS_WAIT_SECS as the process has it:
//! only the binary reads that variable (SPEC-oplog, locks).

fn main() {
    std::process::exit(cli::main_entry(std::env::var_os("WUJI_FOLDERS_WAIT_SECS")))
}
