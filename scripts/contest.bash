# AtCoder のコンテスト用のシェル関数。~/.bashrc から読み込む:
#   source ~/atcoder/scripts/contest.bash
#
# ac abc488 → $ac_target に abc488 を入れ、コンテストを作って A 問題を開く
#             （作成済みなら開くだけ）。裏で A 問題のテストを走らせてビルドを先に済ませる
#             Neovim を開く前にコンテストの URL を表示する（ターミナルからリンクを開ける）
#             そのあとは nvim $ac_target/src/bin/b.rs や cargo compete t b -p $ac_target が使える
ac() {
    [ -n "$1" ] || { echo "使い方: ac <コンテスト名>" >&2; return 1; }
    ac_target="$1"
    cd ~/atcoder || return
    [ -d "$ac_target" ] || cargo compete new "$ac_target" || return
    (cargo compete test a --package "$ac_target" >"target/warmup-$ac_target.log" 2>&1 &)
    echo "https://atcoder.jp/contests/$ac_target"
    nvim "$ac_target/src/bin/a.rs"
}
