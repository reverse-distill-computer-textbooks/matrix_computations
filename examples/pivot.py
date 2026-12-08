"""Packed partial-pivoted LU for small, moderately scaled real matrices."""
from math import isfinite


def factor(a):
    n=len(a)
    if not n or any(len(row)!=n or not all(map(isfinite,row)) for row in a):
        raise ValueError("expected a finite square matrix")
    f=[row.copy() for row in a]
    p=list(range(n))
    for k in range(n):
        pivot=max(range(k,n),key=lambda i: abs(f[i][k]))
        if f[pivot][k]==0:
            raise ValueError("zero computed pivot")
        # Swap the entire packed row, including already computed L entries.
        f[k],f[pivot]=f[pivot],f[k]
        p[k],p[pivot]=p[pivot],p[k]
        for i in range(k+1,n):
            f[i][k] /= f[k][k]
            for j in range(k+1,n):
                f[i][j] -= f[i][k]*f[k][j]
    return p,f


def solve(p,f,b):
    n=len(p)
    if len(b)!=n:
        raise ValueError("right-hand side has wrong size")
    x=[b[i] for i in p]
    for i in range(n):
        x[i] -= sum(f[i][j]*x[j] for j in range(i))
    for i in reversed(range(n)):
        x[i] = (x[i]-sum(f[i][j]*x[j] for j in range(i+1,n)))/f[i][i]
    return x


def check(a, expected):
    n=len(a)
    p,f=factor(a)
    b=[sum(x*y for x,y in zip(r,expected,strict=True)) for r in a]
    assert sorted(p)==list(range(n))
    def l(i,t):
        return 1.0 if i==t else f[i][t] if i>t else 0.0
    def u(t,j):
        return f[t][j] if t<=j else 0.0
    scale=max(abs(x) for r in a for x in r)
    assert max(abs(a[p[i]][j]-sum(l(i,t)*u(t,j) for t in range(n)))
               for i in range(n) for j in range(n)) < 2e-14*scale
    x=solve(p,f,b)
    assert max(abs(y-z) for y,z in zip(x,expected,strict=True)) < 1e-11
    assert max(abs(v-sum(c*y for c,y in zip(row,x,strict=True)))
               for v,row in zip(b,a,strict=True)) < 1e-11*scale
    return p


def main():
    assert check([[0.,2.],[3.,1.]], [2.,-1.]) == [1,0]
    for n in range(2,9):
        for seed in range(97):
            a=[[float((11*i+7*j+seed+i*j*(seed+1))%17-8) for j in range(n)] for i in range(n)]
            for i in range(n):
                a[i][i] += 32*n
            shift=seed%n
            a=a[shift:]+a[:shift]
            check(a,[float((i*7+seed)%13-6) for i in range(n)])
    try:
        factor([[1.,2.],[2.,4.]])
    except ValueError:
        pass
    else:
        raise AssertionError("singular fixture accepted")
    print("679 permuted systems, one forced first pivot, one singular rejection passed")


if __name__=="__main__":
    main()
