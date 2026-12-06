use itertools::*;
use proconio::input;

fn main() {
    input! {
        n: usize,
        m: usize,
        s: [(i64, i64); n],
        t: [(i64, i64); m],
    }

    let s = s.into_iter().map(encode).sorted().collect_vec();
    let t = t.into_iter().map(encode).sorted().collect_vec();
    let k1 = t[0] - s[0];
    let k2 = t[m - 1] - s[n - 1];

    let u =
        [k1, k2].iter().flat_map(|&k| s.iter().map(move |&v| v + k)).sorted().dedup().collect_vec();

    if u == t {
        println!("2");
        let (r, c) = decode(k1);
        println!("{r} {c}");
        let (r, c) = decode(k2);
        println!("{r} {c}");
    } else {
        println!("-1");
    }
}

// ------------------------------------------------------------------------------------------------
// libs
// 以下のコードには、コンテスト前に生成 AI を用いて作成し公開したものを含みます。
// 参照: https://github.com/virtual-hippo/atcoder
// ------------------------------------------------------------------------------------------------
const BASE: i64 = 10_000_000;

fn encode((r, c): (i64, i64)) -> i64 {
    r * BASE + c
}

fn decode(k: i64) -> (i64, i64) {
    let r = (k + BASE / 2).div_euclid(BASE);
    (r, k - r * BASE)
}
