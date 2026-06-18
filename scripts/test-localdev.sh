#!/bin/sh
set -eu

# テストはローカル開発環境であることを明示した場合だけ実行する。
# 誤って本番相当の環境変数や外部設定を使わないための入口にしている。
if [ "${1:-}" != "--env=localdev" ]; then
  echo "tests require --env=localdev" >&2
  exit 2
fi

shift
APP_ENV=localdev /Users/ishiooon/.cargo/bin/cargo test "$@"

# npm配布用の薄いラッパーも、同じローカル開発入口から検証する。
if ls tests/*.test.mjs >/dev/null 2>&1; then
  node --test tests/*.test.mjs
fi
