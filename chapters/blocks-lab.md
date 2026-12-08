# Lab · Blocked matrix multiplication

## The invariant is a sum of block products

If A has shape m×k and B has shape k×n, each output tile C[I,J] receives the sum of A[I,T]B[T,J] across the shared-dimension tiles T. Bounds at the three right edges are independent. For example, tile size two on (m,k,n)=(3,5,4) leaves one row in the final I tile and one shared index in the final T tile, but the final J tile is full.

![An output tile is updated from a left operand tile and a right operand tile](../diagrams/tile.svg)

The innermost j loop traverses B's row and the matching output row contiguously in this row-major representation. The outer loops make ranges of the three operands available for reuse. The teaching code does neither packing nor low-level vectorization, and the relative performance of its loops is not measured. Tile sizes that fit a particular cache and layout need not generalize.

## Reproduce the test

- [Python source](../examples/blocked.py)
- [Rust source](../examples/blocked.rs)

```sh
python3 examples/blocked.py
rustc --edition=2021 -D warnings examples/blocked.rs -o blocked-lab
./blocked-lab
```

There are 729 independent triples of dimensions (each dimension 1–9) and six tile sizes per triple, totaling 4,374 comparisons against an independently written dot-product reference. Both versions also check a known product and reject a tile size of zero. Integer tests isolate indexing mistakes from rounding; Rust explicitly detects overflow in the blocked calculation, while Python uses unbounded integers.

## A diagnostic worth trying

Construct A with one nonzero entry at (i,t) and B with one at (t,j). Only (i,j) may change. Move t across a tile boundary and repeat: failure at one boundary suggests the tiling or its bounds are wrong, not an algebraic difference. See [matrix multiplication](01.md).
