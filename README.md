# atcoder

[AtCoder](https://atcoder.jp/) の勉強記録用リポジトリです。

## 技術スタック

| 項目                | 詳細                                                                                |
| ------------------- | ----------------------------------------------------------------------------------- |
| 言語                | Rust (メイン), Python, Shell                                                        |
| Rust ツールチェイン | 1.89.0 (`rustfmt`, `clippy` 含む)                                                   |
| コンテスト管理      | [cargo-compete](https://github.com/qryxip/cargo-compete)                            |
| 主要クレート        | `proconio`, `ac-library-rs`, `itertools`, `num`, `superslice`, `rustc-hash`, `rand` |

## ディレクトリ構成

```
.
├── abc/                # AtCoder Beginner Contest
│   ├── 001-100/
│   ├── 101-200/
│   ├── 201-300/
│   ├── 301-400/
│   └── 401-500/
├── arc/                # AtCoder Regular Contest
├── adt/                # AtCoder Daily Training
├── awc/                # AtCoder Weekday Contest
├── dp/                 # Educational DP Contest
├── tdpc/               # Typical DP Contest
├── typical90/          # 競プロ典型 90 問
├── tessoku-book/       # 競技プログラミングの鉄則 演習問題
├── joi/                # JOI
├── practice2/          # AtCoder Library Practice Contest
├── lib/                # 自作ライブラリ (スニペットにして使う)
├── snippets/           # lib から生成したスニペット (rust.json)
├── scripts/            # 補助スクリプト
├── memo.md             # 勉強したことのメモ
├── Manhattan distance memo.md  # マンハッタン距離の O(N) 解法メモ
├── compete.toml        # cargo-compete 設定
├── rust-toolchain.toml # Rust ツールチェイン設定
└── rustfmt.toml        # rustfmt 設定
```

## セットアップ

### 前提

- [Rust](https://www.rust-lang.org/tools/install) (1.89.0)
- [cargo-compete](https://github.com/qryxip/cargo-compete)
- [cargo-snippet](https://github.com/hatoo/cargo-snippet): `cargo install cargo-snippet --features="binaries"`
- Neovim の設定は [dotfiles](https://github.com/virtual-hippo/dotfiles) の `nvim/`。`ac` 関数も dotfiles の `bash/bashrc` から読み込まれる

### ワークスペース (ルートの Cargo.toml)

ルートの `Cargo.toml` は Git で管理していないので、環境を作り直すときは次の内容で手で作る。

```toml
[workspace]
resolver = "2"

members = [
  "tessoku-book",
  "lib",
  # ルートにある abc185 / abc488 などのコンテストをまとめて入れる (abc/ には一致しない)
  "abc[0-9]*",
]
```

- コンテストを `abc/` に移したり消したりすると、`members` から自動で外れる
- **一致するディレクトリが 1 つもないと、ワークスペース全体がエラーになる** (Cargo はパターンをそのままのパスとして扱う)。ルートにコンテストを 1 つは残しておく
- `"abc*"` のように `abc/` に一致するパターンもエラーになる (`Cargo.toml` がないため)

### 新しいコンテストを始める

```bash
ac abc488                          # 作成して A 問題を Neovim で開く。裏で A 問題のテストを走らせ、ビルドを先に済ませる
nvim $ac_target/src/bin/b.rs       # $ac_target にコンテスト名が入っている
cargo compete t b -p $ac_target
```

`ac` は `scripts/contest.bash` のシェル関数。作成済みのコンテストなら開くだけ。ビルドのログは `target/warmup-<コンテスト>.log`。

### テスト & 提出

```bash
# テストケースを実行
cargo compete t a

# 提出
cargo compete s a
```

Neovim では `<Leader>t` でテスト、`<Leader>s` で提出。

## ライブラリとスニペット

`lib/src` の関数や構造体に `#[snippet("lib_xxx")]` を付けると、Neovim で `lib_xxx` と打ったときに補完候補に出て、`<Tab>` でコードがまるごと入る。`lib` まで打つと一覧が出る。

- 候補に出るのはファイルの一番外側 (関数を定義できる場所) だけ
- `struct` と `impl` など部品が複数あるときは、同じ名前を付けると 1 つのスニペットにまとまる
- `use` が要るときは `#[snippet("lib_xxx", prefix = "use std::cmp::Reverse;")]`
- ライブラリを直したら `./scripts/snippet.sh` で `snippets/rust.json` を作り直し、Neovim を開き直す
- ドキュメントコメント中のコード例 (doctest) は生成時に取り除く

## テンプレート

`cargo compete new` で生成されるソースコードのテンプレート (compete.toml で定義)。ライブラリのコードはテンプレートに入れず、必要なものをスニペットで入れる。

```rust
// このコードには、コンテスト前に生成 AI を用いて作成し公開したライブラリを含むことがあります: https://github.com/virtual-hippo/atcoder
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
    }

    let ans = 0;
    println!("{}", ans);
}
```

## リンク

- [AtCoder](https://atcoder.jp/)
- [cargo-compete](https://github.com/qryxip/cargo-compete)
- [ac-library-rs](https://github.com/rust-lang-ja/ac-library-rs)
