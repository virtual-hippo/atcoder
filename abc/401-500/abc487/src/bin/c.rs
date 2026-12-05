#![allow(unused_imports)]
use ac_library::*;
use itertools::*;
use proconio::{input, marker::*};
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::*;
use superslice::Ext;

fn main() {
    input! {
        n: usize,
        a: [[usize; n]; n],
    }

    let mut dist = vec![vec![usize::MAX; n]; n];
    let mut queue = VecDeque::new();

    queue.push_back((0, 0));
    dist[0][0] = 1;

    while let Some((i, j)) = queue.pop_front() {
        let x = a[i][j];

        for (ni, nj) in neighbors(i, j, n, n) {
            let y = a[ni][nj];
            let ok = if (i + j) % 2 == 1 { y > x } else { y < x };

            if ok && dist[ni][nj] == usize::MAX {
                dist[ni][nj] = dist[i][j] + 1;
                queue.push_back((ni, nj));
            }
        }
    }

    let ans = dist[n - 1][n - 1];
    if ans == usize::MAX {
        println!("-1");
    } else {
        println!("{}", ans);
    }
}

// ------------------------------------------------------------------------------------------------
// libs
// ------------------------------------------------------------------------------------------------
pub fn print_vec_1line<T: std::fmt::Display>(arr: &[T]) {
    let msg = arr.iter().map(|x| format!("{}", x)).join(" ");
    println!("{}", msg);
}

/// (i, j) の上下左右のうち、h×w のグリッド内にあるマスを返す
pub fn neighbors(i: usize, j: usize, h: usize, w: usize) -> impl Iterator<Item = (usize, usize)> {
    [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().filter_map(move |(di, dj)| {
        let ni = i.checked_add_signed(di)?;
        let nj = j.checked_add_signed(dj)?;
        (ni < h && nj < w).then_some((ni, nj))
    })
}
