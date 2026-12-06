pub fn n_digits(n: u64) -> u32 {
    n.checked_ilog10().unwrap_or(0) + 1
}
