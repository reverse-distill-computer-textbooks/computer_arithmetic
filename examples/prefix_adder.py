"""Model inclusive parallel-prefix carries without using integer add for the sum."""
MASK = 255


def add8(a: int, b: int, cin: int = 0) -> tuple[int, int]:
    if not (0 <= a <= MASK and 0 <= b <= MASK and cin in (0, 1)):
        raise ValueError("expected two bytes and one carry-in bit")
    bit_p = p = a ^ b
    g = a & b
    # Each snapshot doubles the covered span. Truncated lower groups are
    # already complete and retain the identity for missing predecessors.
    for distance in (1, 2, 4):
        g = (g | (p & (g << distance))) & MASK
        p = (p & ((p << distance) | ((1 << distance) - 1))) & MASK
    carries_out = g | (p if cin else 0)
    carries_in = (carries_out << 1) | cin
    return (bit_p ^ carries_in) & MASK, (carries_out >> 7) & 1


if __name__ == "__main__":
    for a in range(256):
        for b in range(256):
            for cin in (0, 1):
                s, cout = add8(a, b, cin)
                assert s | (cout << 8) == a + b + cin
    print("Prefix adder: all 131072 input triples passed")
