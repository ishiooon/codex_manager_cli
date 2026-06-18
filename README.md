# codex_manager_cli

複数プロジェクトで並行稼働する Codex CLI を横断監視し、承認、追加指示、完了後の再開、失敗後の再実行を一つの TUI から扱うための新規アプリケーションです。

## 現在の状態

実用MVPとして、Rust + ratatui の基本画面、対話TUI、プロジェクト詳細、横断キュー下書き、保存前データ生成、npm 薄ラッパーを実装しています。

- [Codex Manager TUI 設計書](docs/superpowers/specs/2026-06-18-codex-manager-tui-design.md)
- [初回MVP実装計画](docs/superpowers/plans/2026-06-18-initial-mvp.md)
- [対話TUIスケルトン実装計画](docs/superpowers/plans/2026-06-19-interactive-tui-skeleton.md)
- [実用MVP完成計画](docs/superpowers/plans/2026-06-19-practical-mvp-completion.md)

## 実装済み

- `SessionSnapshot` による Codex セッション状態の正規化
- 承認待ち、入力待ち、完了、失敗、停止、長時間無応答向けの横断キュー生成
- `ps` 出力から Codex CLI プロセスを抽出する純粋パーサー
- `Manager Codex`、`Main`、管理対象一覧、横断キューを表示する ratatui 画面
- `Main` と `Project Detail` の表示切り替え
- 右キューの選択表示と再プロンプト下書き表示
- 設定、管理対象プロジェクト、管理ログの保存前テキスト生成
- `q` / `Esc` で終了し、`j` / `k` または上下キーで管理対象を選ぶ対話TUI
- `--once --no-color --env=localdev` による一回描画
- npm `bin` から Rust 本体を起動する薄いラッパー

## 操作キー

- `j` / `Down`: 次の管理対象を選択
- `k` / `Up`: 前の管理対象を選択
- `Tab`: 次の横断キュー項目を選択
- `Shift+Tab`: 前の横断キュー項目を選択
- `Enter`: 選択中キュー項目の再プロンプト下書きを確認
- `q` / `Esc`: 終了

## 現在の安全境界

このMVPは監視と下書き確認までを扱います。外部TTYへの入力送信、承認応答、Codex新規起動、app-server通信、nvimモーダル起動はまだ実行しません。

## ローカル実行

通常起動は対話端末の中で実行します。標準出力がパイプや自動テストに接続されている場合は、端末要件のエラーで終了します。

```bash
npm test -- --env=localdev
```

```bash
cargo run -- --env=localdev
```

```bash
cargo run -- --once --no-color --env=localdev
```

```bash
node bin/codex-manager-cli.js --once --no-color --env=localdev
```

## 配布方針

将来的には GitHub Release と npm パッケージの両方で配布し、`npx codex-manager-cli` から OS と CPU に合うビルド済みバイナリを起動できる形を目指します。
