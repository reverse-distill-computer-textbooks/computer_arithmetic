//! An unsigned 64-bit radix-2 root, consuming two radicand bits per cycle.
pub fn root_and_remainder(n: u64) -> (u64, u64) {
    let (mut root, mut remainder) = (0, 0);
    for i in (0..32).rev() {
        remainder = (remainder << 2) | ((n >> (2 * i)) & 3);
        let trial = (root << 2) | 1;
        root <<= 1;
        if remainder >= trial {
            root |= 1;
            remainder -= trial;
        }
    }
    (root, remainder)
}

fn verify(n: u64) {
    let (q, r) = root_and_remainder(n);
    let (q, r, n) = (u128::from(q), u128::from(r), u128::from(n));
    assert!(q*q <= n && n < (q+1)*(q+1));
    assert_eq!(n, q*q + r);
    assert!(r < 2*q + 1);
}

fn main() {
    let mut edges = std::collections::BTreeSet::from([u64::MAX, 1_u64 << 63]);
    for k in [1_u64, 2, 255, 256, 65_535, 65_536, (1_u64 << 32) - 1] {
        let square = k*k;
        edges.extend([square-1, square, square+1]);
    }
    for n in 0..(1 << 16) { verify(n); }
    for &n in &edges { verify(n); }
    assert_eq!(root_and_remainder(75), (8, 11));
    println!("Root/remainder: all 65536 u16 values and {} boundary cases passed", edges.len());
}
