# Reading plan

## Choose the property you actually need

Decide whether you need an answer vector, an orthogonal basis, a few eigenpairs, or an action on a vector. These are different interfaces. For instance, forming a dense matrix exponential to compute one exponential-vector product may be unnecessary even when a dense exponential algorithm is perfectly valid.

| Start with | Then ask |
| --- | --- |
| [Matrix multiplication](01.md) | Which operands or tiles will each loop reuse? Where are the edge tiles? |
| [Matrix analysis](02.md) and [linear solves](03.md) | Is the error acceptable relative to the scale of the input? What does conditioning allow you to infer? |
| [Special systems](04.md) and [least squares](05.md) | What structure can a factorization exploit without invalidating the problem? |
| [Unsymmetric](07.md) and [symmetric eigenproblems](08.md) | How should you check individual vectors versus the subspace spanned by them? |
| [Sparse eigenvalues](10.md) and [sparse solves](11.md) | Does the method need entries, a factor or only operator products? |
| [Structured problems](12.md) | Does the representation survive the operations you need? |

## Run two checks

- [Blocked multiplication](blocks-lab.md): change the shape and tile size, then check the actual entries instead of only a checksum.
- [Pivoted LU](pivot-lab.md): a matrix can be nonsingular while its first pivot is zero. Observe that the permutation acts on the original right-hand side as well as the rows of the matrix.

## Source and scope

The [Hopkins Press fourth-edition contents](https://www.press.jhu.edu/books/title/10678/matrix-computations) establish the chapter and section order. These are original study notes and exercises, not a transcription.
