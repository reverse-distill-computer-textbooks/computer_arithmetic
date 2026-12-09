"""An unsigned 64-bit radix-2 root, consuming two radicand bits per cycle."""
from math import isqrt as reference

MAX = (1 << 64) - 1


def root_and_remainder(n: int) -> tuple[int, int]:
    if not 0 <= n <= MAX:
        raise ValueError("expected an unsigned 64-bit radicand")
    root = remainder = 0
    for shift in range(62, -1, -2):
        remainder = (remainder << 2) | ((n >> shift) & 3)
        trial = (root << 2) | 1
        root <<= 1
        if remainder >= trial:
            root |= 1
            remainder -= trial
    return root, remainder


if __name__ == "__main__":
    edges = {MAX, 1 << 63}
    for k in (1, 2, 255, 256, 65_535, 65_536, (1 << 32) - 1):
        edges.update(k * k + d for d in (-1, 0, 1))
    for n in (*range(1 << 16), *sorted(edges)):
        q, r = root_and_remainder(n)
        assert q == reference(n) and n == q*q + r and 0 <= r < 2*q + 1
    assert root_and_remainder(75) == (8, 11)
    print(f"Root/remainder: all 65536 u16 values and {len(edges)} boundary cases passed")
