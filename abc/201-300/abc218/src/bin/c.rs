// このコードには、コンテスト前に生成 AI を用いて作成し公開したライブラリを含むことがあります: https://github.com/virtual-hippo/atcoder
use itertools::*;
use proconio::{input, marker::*};

fn main() {
    input! {
        n: usize,
        s: [Chars; n],
        t: [Chars; n],
    }

    let s = iproduct!(0..n, 0..n)
        .filter(|&(i, j)| s[i][j] == '#')
        .map(|(i, j)| (i as i64, j as i64))
        .sorted()
        .collect_vec();
    let t = iproduct!(0..n, 0..n)
        .filter(|&(i, j)| t[i][j] == '#')
        .map(|(i, j)| (i as i64, j as i64))
        .sorted()
        .collect_vec();

    let ans = std::iter::successors(Some(s), |s| {
        Some(s.iter().map(|&(i, j)| (j, n as i64 - 1 - i)).sorted().collect_vec())
    })
    .take(4)
    .map(|s| {
        let di = t[0].0 - s[0].0;
        let dj = t[0].1 - s[0].1;

        s.iter().map(|&(i, j)| (i + di, j + dj)).collect_vec()
    })
    .any(|u| u == t);

    println!("{}", if ans { "Yes" } else { "No" });
}
