const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

pub fn hash_key(prefix: &str, fields: &[&[u8]]) -> String {
    let hash = fields
        .iter()
        .flat_map(|field| field.iter().chain(std::iter::once(&0u8)))
        .fold(FNV_OFFSET, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME));
    format!("{prefix}-{hash:016x}")
}
