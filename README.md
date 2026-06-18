# codex_manager_cli

複数プロジェクトで並行稼働する Codex CLI を横断監視し、承認、追加指示、完了後の再開、失敗後の再実行を一つの TUI から扱うための新規アプリケーションです。

## 現在の状態

現時点では実装前の設計段階です。初回の設計方針は次の文書にまとめています。

- [Codex Manager TUI 設計書](docs/superpowers/specs/2026-06-18-codex-manager-tui-design.md)

## 配布方針

将来的には GitHub Release と npm パッケージの両方で配布し、`npx codex-manager-cli` から起動できる形を目指します。
