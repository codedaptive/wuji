#[cfg_attr(any(target_os = "macos", windows), allow(dead_code))]
pub(crate) fn block_bytes(blocks: u64, block_size: u64) -> u64 {
    blocks.saturating_mul(block_size)
}
