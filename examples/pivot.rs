//! Partial-pivoted LU, with all earlier multipliers swapped on each pivot.
type Matrix=Vec<Vec<f64>>;
fn factor(a: &[Vec<f64>]) -> Result<(Vec<usize>,Matrix), &'static str> {
    let n=a.len();
    if n==0 || a.iter().any(|r| r.len()!=n || r.iter().any(|x| !x.is_finite())) {
        return Err("expected a finite square matrix");
    }
    let mut f=a.to_vec();
    let mut p: Vec<_>=(0..n).collect();
    for k in 0..n {
        let mut pivot=k;
        for i in k+1..n {
            if f[i][k].abs()>f[pivot][k].abs() {pivot=i;}
        }
        if f[pivot][k]==0.0 {return Err("zero computed pivot");}
        f.swap(k,pivot);
        p.swap(k,pivot);
        let (before,after)=f.split_at_mut(k+1);
        let top=&before[k];
        for row in after {
            row[k]/=top[k];
            let mult=row[k];
            for (x,y) in row[k+1..].iter_mut().zip(&top[k+1..]) {
                *x-=mult*y;
            }
        }
    }
    Ok((p,f))
}
fn solve(p: &[usize], f: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n=p.len();
    assert_eq!(b.len(),n);
    let mut x: Vec<_>=p.iter().map(|&i| b[i]).collect();
    for i in 0..n {
        x[i]-=(0..i).map(|j| f[i][j]*x[j]).sum::<f64>();
    }
    for i in (0..n).rev() {
        x[i]=(x[i]-(i+1..n).map(|j| f[i][j]*x[j]).sum::<f64>())/f[i][i];
    }
    x
}

fn mv(a: &[Vec<f64>], x: &[f64]) -> Vec<f64> {
    a.iter().map(|r| r.iter().zip(x).map(|(s,v)| s*v).sum()).collect()
}

fn check(a: &[Vec<f64>], expected: &[f64]) -> Vec<usize> {
    let n=a.len();
    let (p,f)=factor(a).unwrap();
    let mut q=p.clone();
    q.sort_unstable();
    assert_eq!(q,(0..n).collect::<Vec<_>>());
    let scale=a.iter().flatten().map(|x|x.abs()).fold(0.0,f64::max);
    let l=|i:usize,t:usize| if i==t {1.0} else if i>t {f[i][t]} else {0.0};
    let u=|t:usize,j:usize| if t<=j {f[t][j]} else {0.0};
    for i in 0..n {
        for j in 0..n {
            let prod=(0..n).map(|t| l(i,t)*u(t,j)).sum::<f64>();
            assert!((a[p[i]][j]-prod).abs()<2e-14*scale);
        }
    }
    let b=mv(a,expected);
    let x=solve(&p,&f,&b);
    assert!(x.iter().zip(expected).all(|(u,v)| (u-v).abs()<1e-11));
    assert!(mv(a,&x).iter().zip(b).all(|(u,v)| (u-v).abs()<1e-11*scale));
    p
}

fn main() {
    assert_eq!(check(&[vec![0.0,2.0],vec![3.0,1.0]],&[2.0,-1.0]),vec![1,0]);
    for n in 2_i32..=8 {
        for seed in 0..97 {
            let mut a: Matrix=(0..n).map(|i| (0..n).map(|j|
                f64::from((11*i+7*j+seed+i*j*(seed+1))%17-8+if i==j {32*n} else {0})
            ).collect()).collect();
            a.rotate_left((seed%n) as usize);
            let expected: Vec<_>=(0..n).map(|i| f64::from((i*7+seed)%13-6)).collect();
            check(&a,&expected);
        }
    }
    assert!(factor(&[vec![1.0,2.0],vec![2.0,4.0]]).is_err());
    println!("679 permuted systems, one forced first pivot, one singular rejection passed");
}
