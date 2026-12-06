//! 2 つの整数の組 `(r, c)` を 1 つの整数 `r * base + c` にまとめる（エンコード）／元に戻す（デコード）。
//!
//! 「1 時間 30 分 = 90 分」と同じ発想。`base` が「60」にあたる。
//!
//! # 使える条件
//!
//! 列 `c` が **`-base / 2 <= c < base / 2`** の範囲に入っていること。
//! この範囲なら、次の性質がすべて成り立つ。
//!
//! - **元に戻せる**: `decode(encode(p)) == p`（`c` が負でも OK）
//! - **足し算が保たれる**: `encode(a) + encode(b) == encode(a + b)`（マスを「ずらす」計算が整数の足し算でできる）
//! - **辞書順が保たれる**: `a < b`（タプルの辞書順）⇔ `encode(a) < encode(b)`（並べ替えの結果が同じ）
//!
//! また、`r * base` が `i64` に収まる必要がある（`i64` の上限は約 9.2 × 10^18）。
//!
//! # base の決め方
//!
//! 列として出てくる値（入力・ずらした後・ずらす量）の絶対値の最大を見積もり、
//! その 2 倍より大きく、余裕を持って 10 倍くらいの切りのいい数にする。
//!
//! # 例
//!
//! ```
//! use abclib::pair_codec::{decode, encode};
//!
//! assert_eq!(encode((3, 7)), 30_000_007);
//! assert_eq!(decode(encode((1, -1))), (1, -1));
//! ```

use cargo_snippet::snippet;

/// 既定の base。列の絶対値が 5 × 10^6 未満なら使える。
#[snippet("lib_pair_codec")]
pub const BASE: i64 = 10_000_000;

/// `(r, c)` を `r * BASE + c` にまとめる。
#[snippet("lib_pair_codec")]
pub fn encode(p: (i64, i64)) -> i64 {
    encode_with(BASE, p)
}

/// [`encode`] の逆。列が負でも正しく戻せる。
#[snippet("lib_pair_codec")]
pub fn decode(k: i64) -> (i64, i64) {
    decode_with(BASE, k)
}

/// base を指定して `(r, c)` を `r * base + c` にまとめる。
///
/// デバッグビルドでは、列が `-base / 2 <= c < base - base / 2` の範囲外なら panic する
/// （base が偶数なら `base - base / 2` は `base / 2` と同じ）。
#[snippet("lib_pair_codec")]
pub fn encode_with(base: i64, (r, c): (i64, i64)) -> i64 {
    debug_assert!(base >= 2, "base は 2 以上にしてください: {base}");
    debug_assert!(-base / 2 <= c && c < base - base / 2, "列 {c} が範囲外です（base = {base}）");
    r * base + c
}

/// base を指定して [`encode_with`] の逆を計算する。
///
/// 「`k` に一番近い `base` の倍数」を四捨五入で探し、それを `r * base` とみなす。
/// `base / 2` を足してから、小さいほうへ切り捨てる（`div_euclid`）。
/// `/` は 0 に向かって切り捨てるので、`k` が負のときに 1 ずれてしまう。
#[snippet("lib_pair_codec")]
pub fn decode_with(base: i64, k: i64) -> (i64, i64) {
    let r = (k + base / 2).div_euclid(base);
    (r, k - r * base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // ---------- 具体例のテスト ----------

    #[test]
    fn encode_simple() {
        assert_eq!(encode((0, 0)), 0);
        assert_eq!(encode((3, 7)), 30_000_007);
        assert_eq!(encode((1, -1)), 9_999_999);
        assert_eq!(encode((-1, 1)), -9_999_999);
    }

    #[test]
    fn decode_negative_column() {
        // `/` と `%` で戻すと失敗していた例
        assert_eq!(decode(9_999_999), (1, -1));
        assert_eq!(decode(-9_999_999), (-1, 1));
    }

    #[test]
    fn decode_with_small_base_examples() {
        // base = 10、列は -5..5 の範囲（解説で使った例）
        assert_eq!(decode_with(10, 9), (1, -1));
        assert_eq!(decode_with(10, -9), (-1, 1));
        assert_eq!(decode_with(10, 34), (3, 4));
        assert_eq!(decode_with(10, 16), (2, -4));
    }

    #[test]
    fn decode_with_range_boundaries() {
        // 列の範囲の端: -base/2 と base/2 - 1
        assert_eq!(decode_with(10, encode_with(10, (2, -5))), (2, -5));
        assert_eq!(decode_with(10, encode_with(10, (2, 4))), (2, 4));
        assert_eq!(decode_with(10, encode_with(10, (-2, -5))), (-2, -5));
        assert_eq!(decode_with(10, encode_with(10, (-2, 4))), (-2, 4));
    }

    #[test]
    fn decode_with_odd_base() {
        // 奇数の base でも範囲内なら戻せる（base = 7 → 列は -3..=3）
        for r in -3..=3 {
            for c in -3..=3 {
                assert_eq!(decode_with(7, encode_with(7, (r, c))), (r, c), "(r, c) = ({r}, {c})");
            }
        }
    }

    #[test]
    fn abc487_d_extreme_shift() {
        // ABC487 D で、ずらす量が最も大きくなるケース
        let k = encode((1_000_000, 1)) - encode((1, 1_000_000));
        assert_eq!(decode(k), (999_999, -999_999));
    }

    #[test]
    #[should_panic]
    #[cfg(debug_assertions)]
    fn encode_with_out_of_range_column_panics_in_debug() {
        // base = 10 なら列 5 は範囲外。(1, 5) と (2, -5) が同じ 15 になってしまう
        encode_with(10, (1, 5));
    }

    // ---------- PBT（プロパティベーステスト） ----------
    //
    // ランダムに作った入力で「どんな入力でも成り立つはずの性質」を確かめる。
    // 失敗すると、proptest が失敗する入力をできるだけ小さく縮めて（shrink）教えてくれる。

    /// 既定の BASE で安全に使える範囲
    const R_MAX: i64 = 1_000_000_000; // r * BASE = 10^16 で i64 に余裕で収まる
    const C_MAX: i64 = BASE / 2;

    fn pair() -> impl Strategy<Value = (i64, i64)> {
        (-R_MAX..=R_MAX, -C_MAX..C_MAX)
    }

    /// 足しても列が範囲内に収まる組（列の範囲を半分にしておく）
    fn half_pair() -> impl Strategy<Value = (i64, i64)> {
        (-R_MAX / 2..=R_MAX / 2, -C_MAX / 2..C_MAX / 2)
    }

    proptest! {
        /// 元に戻せる: decode(encode(p)) == p
        #[test]
        fn prop_roundtrip(p in pair()) {
            prop_assert_eq!(decode(encode(p)), p);
        }

        /// 足し算が保たれる: encode(a) + encode(b) == encode(a + b)
        #[test]
        fn prop_additive(a in half_pair(), b in half_pair()) {
            let sum = (a.0 + b.0, a.1 + b.1);
            prop_assert_eq!(encode(a) + encode(b), encode(sum));
            prop_assert_eq!(decode(encode(a) + encode(b)), sum);
        }

        /// 差（ずらす量）も戻せる: decode(encode(a) - encode(b)) == a - b
        #[test]
        fn prop_difference(a in half_pair(), b in half_pair()) {
            prop_assert_eq!(decode(encode(a) - encode(b)), (a.0 - b.0, a.1 - b.1));
        }

        /// 辞書順が保たれる: a と b の大小関係は、エンコード後も同じ
        #[test]
        fn prop_order_preserving(a in pair(), b in pair()) {
            prop_assert_eq!(a.cmp(&b), encode(a).cmp(&encode(b)));
        }

        /// 並べ替えの結果が一致する（ABC487 D で使った性質）
        #[test]
        fn prop_sort_matches(mut v in prop::collection::vec(pair(), 0..50)) {
            let mut encoded: Vec<i64> = v.iter().copied().map(encode).collect();
            v.sort();
            encoded.sort();
            prop_assert_eq!(v.into_iter().map(encode).collect::<Vec<_>>(), encoded);
        }

        /// いろいろな base でも、範囲内なら元に戻せる
        #[test]
        fn prop_roundtrip_any_base(
            (base, p) in (2i64..=1_000_000).prop_flat_map(|base| {
                let lo = -base / 2;
                let hi = base - base / 2; // 列は lo..hi
                (Just(base), (-1_000_000i64..=1_000_000, lo..hi))
            })
        ) {
            prop_assert_eq!(decode_with(base, encode_with(base, p)), p);
        }
    }
}
