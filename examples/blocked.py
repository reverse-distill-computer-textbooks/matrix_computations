"""Exact blocked multiply for small integer matrices, with a scalar oracle."""
from itertools import product


def blocked(a, b, m, k, n, tile):
    if min(m, k, n, tile) <= 0 or len(a) != m*k or len(b) != k*n:
        raise ValueError("incompatible matrix or tile dimensions")
    c = [0] * (m*n)
    for ii in range(0, m, tile):
        for tt in range(0, k, tile):
            for jj in range(0, n, tile):
                for i in range(ii, min(ii+tile, m)):
                    for t in range(tt, min(tt+tile, k)):
                        x = a[i*k+t]
                        for j in range(jj, min(jj+tile, n)):
                            c[i*n+j] += x*b[t*n+j]
    return c


def reference(a, b, m, k, n):
    # Different computation path: transpose B conceptually, then take dot products.
    columns = [b[j::n] for j in range(n)]
    return [
        sum(x*y for x, y in zip(a[i*k:(i+1)*k], col, strict=True))
        for i in range(m) for col in columns
    ]


def main():
    checked = 0
    for m, k, n in product(range(1,10), repeat=3):
        a = [(7*i+3*t+i*t)%11-5 for i in range(m) for t in range(k)]
        b = [(5*t+8*j+2*t*j)%13-6 for t in range(k) for j in range(n)]
        expected = reference(a,b,m,k,n)
        for tile in (1,2,3,4,8,12):
            assert blocked(a,b,m,k,n,tile) == expected, (m,k,n,tile)
            checked += 1
    assert blocked([1,2,3,4,5,6], [1,4,2,5,3,6], 2,3,2, 2) == [14,32,32,77]
    try:
        blocked([1], [1], 1,1,1, 0)
    except ValueError:
        pass
    else:
        raise AssertionError("tile zero accepted")
    print(f"{checked} rectangular/tile cases, one known product, one invalid tile passed")


if __name__ == "__main__":
    main()
