//! Model inclusive parallel-prefix carries for an 8-bit adder.
pub fn add8(a: u8, b: u8, cin: bool) -> (u8, bool) {
    let bit_p = a ^ b;
    let mut p = bit_p;
    let mut g = a & b;
    for distance in [1, 2, 4] {
        g |= p & (g << distance);
        p &= (p << distance) | ((1_u8 << distance) - 1);
    }
    let carries_out = g | if cin { p } else { 0 };
    let carries_in = (carries_out << 1) | u8::from(cin);
    (bit_p ^ carries_in, carries_out & 128 != 0)
}

fn main() {
    for a in 0..=u8::MAX {
        for b in 0..=u8::MAX {
            for cin in [false, true] {
                let (s, cout) = add8(a, b, cin);
                assert_eq!(
                    u16::from(s) | (u16::from(cout) << 8),
                    u16::from(a) + u16::from(b) + u16::from(cin),
                );
            }
        }
    }
    println!("Prefix adder: all 131072 input triples passed");
}
