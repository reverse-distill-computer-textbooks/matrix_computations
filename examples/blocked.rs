//! Exact blocked multiply on small i64 inputs; bounded fixture arithmetic.
fn blocked(a: &[i64], b: &[i64], m: usize, k: usize, n: usize, tile: usize) -> Option<Vec<i64>> {
    if [m,k,n,tile].contains(&0) || m.checked_mul(k)? != a.len() || k.checked_mul(n)? != b.len() {
        return None;
    }
    let mut c=vec![0_i64; m.checked_mul(n)?];
    for ii in (0..m).step_by(tile) {
        for tt in (0..k).step_by(tile) {
            for jj in (0..n).step_by(tile) {
                for i in ii..m.min(ii.saturating_add(tile)) {
                    for t in tt..k.min(tt.saturating_add(tile)) {
                        let x=a[i*k+t];
                        for j in jj..n.min(jj.saturating_add(tile)) {
                            let ij=i*n+j;
                            c[ij]=c[ij].checked_add(x.checked_mul(b[t*n+j])?)?;
                        }
                    }
                }
            }
        }
    }
    Some(c)
}

fn reference(a: &[i64], b: &[i64], k: usize, n: usize) -> Vec<i64> {
    let bt: Vec<Vec<_>>=(0..n).map(|j| b.iter().skip(j).step_by(n).copied().collect()).collect();
    a.chunks_exact(k).flat_map(|row| bt.iter().map(move |col| {
        row.iter().zip(col).map(|(x,y)| x*y).sum()
    })).collect()
}

fn main() {
    let mut checked=0;
    for m in 1..10 {
        for k in 1..10 {
            for n in 1..10 {
                let a: Vec<_>=(0..m).flat_map(|i| (0..k).map(move |t| (7*i+3*t+i*t)%11-5)).collect();
                let b: Vec<_>=(0..k).flat_map(|t| (0..n).map(move |j| (5*t+8*j+2*t*j)%13-6)).collect();
                let expected=reference(&a,&b,k as usize,n as usize);
                for tile in [1,2,3,4,8,12] {
                    assert_eq!(blocked(&a,&b,m as usize,k as usize,n as usize,tile).unwrap(),expected);
                    checked+=1;
                }
            }
        }
    }
    assert_eq!(blocked(&[1,2,3,4,5,6], &[1,4,2,5,3,6], 2,3,2,2), Some(vec![14,32,32,77]));
    assert_eq!(blocked(&[1], &[1], 1,1,1,0),None);
    println!("{checked} rectangular/tile cases, one known product, one invalid tile passed");
}
