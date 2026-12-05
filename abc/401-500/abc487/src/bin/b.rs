#![allow(unused_imports)]
use ac_library::*;
use itertools::*;
use proconio::{input, marker::*};
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::*;
use superslice::Ext;

fn main() {
    input! {
        a: usize,
        b: usize,
    }

    let a = a * 10000;
    let b = b * 10000;

    let mut v = 0;
    let mut now = a;
    let mut cnt = 0;

    while now > 0 {
        v += now;
        cnt += 1;
        now /= 2;
        if v >= b {
            println!("{}", cnt);
            return;
        };
    }

    println!("{}", -1);
}

// ------------------------------------------------------------------------------------------------
// libs
// ------------------------------------------------------------------------------------------------
pub fn print_vec_1line<T: std::fmt::Display>(arr: &[T]) {
    let msg = arr.iter().map(|x| format!("{}", x)).join(" ");
    println!("{}", msg);
}
