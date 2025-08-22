/// Calculates `n^k`.
pub fn pow(n: u64, k: u64) -> u64 {
    let mut p = 1;
    for _ in 0..k {
        p *= n
    }
    p
}

/// Calculates the ceiling of log base 2.
/// In practical terms, this is the number of bits required to store a value.
pub fn clog2(n: u64) -> u64 {
    let mut result = 0;
    while n > (1 << result) {
        result += 1;
    }
    result
}

/// Returns whether the given value is exactly a power of 2.
pub fn is_pow2(n: u64) -> bool {
    n != 0 && (n & (n - 1)) == 0
}
