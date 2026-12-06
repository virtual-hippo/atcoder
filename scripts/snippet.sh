#!/usr/bin/env bash
# lib/src の #[snippet("lib_xxx")] が付いたコードから、スニペット集 snippets/rust.json を作る。
# Neovim（init.lua）が起動時にこのファイルを読み、rust-analyzer の補完候補に lib_xxx を追加する。
#
# ライブラリを直したら実行する:  ./scripts/snippet.sh
# 反映するには Neovim を開き直す（または :lsp restart）
set -euo pipefail
cd "$(dirname "$0")/.."
cargo snippet -t vscode lib/src | python3 -c '
# ドキュメントコメント中のコード例（``` で囲まれた doctest）は提出コードに不要なので取り除く
import json, sys
snippets = json.load(sys.stdin)
for s in snippets.values():
    body, in_code = [], False
    for line in s["body"]:
        is_doc = line.lstrip().startswith("///")
        if is_doc and "```" in line:
            in_code = not in_code
            continue
        if not (in_code and is_doc):
            body.append(line)
    s["body"] = body
json.dump(snippets, sys.stdout, ensure_ascii=False, indent=2)
' > snippets/rust.json
echo "snippets/rust.json を更新しました（$(grep -c '"prefix"' snippets/rust.json) 個）"
