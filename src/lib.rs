pub fn compute_score(items: &[u64]) -> u64 {
    items
        .iter()
        .enumerate()
        .fold(0u64, |acc, (idx, &val)| {
            acc.wrapping_add(val.wrapping_mul((idx as u64) + 1) ^ 0x9E37_79B9_7F4A_7C15)
        })
}