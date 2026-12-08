# Lab · Pivoted LU and the permutation you actually applied

## Preserve the right identity

Store the strict lower triangle of L (implicit ones on the diagonal) and U in the same array. At elimination step k, select a largest-magnitude entry in column k below or on the diagonal and swap that row into place. Swap the complete packed row, including earlier L multipliers. Let p[i] be the original row in position i; then PA means A gathered in order p. The factorization being tested is PA=LU.

On A=[[0,2],[3,1]], unpivoted elimination stops immediately, but the system is nonsingular. The first row interchange gives p=[1,0]. Solve Ly=Pb and then Ux=y, without forming an inverse.

## Separate structural and numerical checks

Verify p is a valid permutation and compare every entry of PA with an independently computed triangular product. Manufacture the right-hand side using a known solution, then verify both coordinate accuracy and the original residual b−Ax. The residual and the known solution answer different questions; on a substantially ill-conditioned input, a tiny residual alone would not establish forward accuracy.

## Reproduce the test

- [Python source](../examples/pivot.py)
- [Rust source](../examples/pivot.rs)

```sh
python3 examples/pivot.py
rustc --edition=2021 -D warnings examples/pivot.rs -o pivot-lab
./pivot-lab
```

Both versions test 679 permuted diagonally dominant systems, a forced initial row swap and an exactly singular example. The zero computed pivot test is not a rank-revealing method. The examples use modest values; scaling, extreme-range safeguards, refinement and growth reporting would all matter in a production solver. See [general linear systems](03.md).
