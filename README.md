# codex_manager_cli

複数プロジェクトで並行稼働する Codex CLI を横断監視し、承認、追加指示、完了後の再開、失敗後の再実行を一つの TUI から扱うための新規アプリケーションです。

## 現在の状態

初回MVPとして、Rust + ratatui の一回描画TUIと npm 薄ラッパーを実装しています。

- [Codex Manager TUI 設計書](docs/superpowers/specs/2026-06-18-codex-manager-tui-design.md)
- [初回MVP実装計画](docs/superpowers/plans/2026-06-18-initial-mvp.md)

## 実装済み

- `SessionSnapshot` による Codex セッション状態の正規化
- 承認待ち、入力待ち、完了、失敗、停止、長時間無応答向けの横断キュー生成
- `ps` 出力から Codex CLI プロセスを抽出する純粋パーサー
- `Manager Codex`、`Main`、管理対象一覧、横断キューを表示する ratatui 画面
- `--once --no-color --env=localdev` による一回描画
- npm `bin` から Rust 本体を起動する薄いラッパー

## ローカル実行

現時点では一回描画モードのみ実装しています。通常の対話TUI起動は次の実装段階です。

```bash
npm test -- --env=localdev
```

```bash
cargo run -- --once --no-color --env=localdev
```

```bash
node bin/codex-manager-cli.js --once --no-color --env=localdev
```

## 配布方針

将来的には GitHub Release と npm パッケージの両方で配布し、`npx codex-manager-cli` から OS と CPU に合うビルド済みバイナリを起動できる形を目指します。
