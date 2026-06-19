# codex_manager_cli

複数プロジェクトで並行稼働する Codex CLI を横断監視し、承認、追加指示、完了後の再開、失敗後の再実行を一つの TUI から扱うための新規アプリケーションです。

## 現在の状態

実用MVPとして、Rust + ratatui の基本画面、対話TUI、プロジェクト詳細、横断キュー、保存領域、Codex履歴読み取り、確認付き操作計画、Codex/nvim起動計画、npm 薄ラッパー、CIを実装しています。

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
- `.codex-manager/` 配下の設定、管理対象プロジェクト、管理ログ、会話ログ、スナップショット保存領域の初期化
- 設定、管理対象プロジェクト、管理ログ、会話ログのテキスト生成と読み直し
- 明示されたCodex履歴ディレクトリからのセッション復元
- プロセス検出と履歴由来セッションの重複排除
- 信頼済みプロジェクトだけを対象にした確認付き操作計画
- `codex --cd <project>` と `codex --cd <project> exec <prompt>` の安全なコマンド計画
- `nvim` または `$EDITOR` の安全なコマンド計画
- `q` / `Esc` で終了し、`j` / `k` または上下キーで管理対象を選ぶ対話TUI
- `s` で設定、`?` でヘルプ、`a` で選択中キューの操作確認、`l` でCodex起動確認、`e` でnvim起動確認を表示
- `--once --no-color --env=localdev` による一回描画
- `--history-dir=<path>` によるテスト可能な履歴読み取り
- `--data-dir=<path>` と `--settings=<path>` による明示的な設定読み取り
- npm `bin` から Rust 本体を起動する薄いラッパー
- GitHub Actionsでのformat、clippy、test、release build、npm pack dry-run

## 操作キー

- `j` / `Down`: 次の管理対象を選択
- `k` / `Up`: 前の管理対象を選択
- `Tab`: 次の横断キュー項目を選択
- `Shift+Tab`: 前の横断キュー項目を選択
- `Enter`: 選択中キュー項目の再プロンプト下書きを確認
- `s`: 設定画面を表示
- `?`: ヘルプを表示
- `a`: 選択中キューの操作確認を表示
- `l`: Codex起動確認を表示
- `e`: nvim起動確認を表示
- `q` / `Esc`: 終了

## 現在の安全境界

このMVPは、外部操作を直接シェル文字列として実行しません。Codex起動、再プロンプト、nvim起動は、信頼済みプロジェクトと確認済みコマンド計画を通す前提で扱います。`yes/no` 型の単純承認待ちは自動承認せず、影響確認だけを表示します。`codex app-server` は実験的なため、現時点では `codex app-server --transport stdio` の計画を作れる境界に留めています。

## 保存領域

保存領域は、指定した基準ディレクトリの `.codex-manager/` です。初期化時に次のファイルを作ります。

- `settings.toml`
- `projects.toml`
- `manager.log.jsonl`
- `conversation.log.jsonl`
- `snapshots.jsonl`

一回描画モードは、明示的に初期化を求めない限り保存領域を書き換えません。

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
cargo run -- --once --no-color --env=localdev --history-dir=/path/to/history
```

```bash
node bin/codex-manager-cli.js --once --no-color --env=localdev
```

## 配布方針

GitHub Release と npm パッケージの両方で配布し、`npx codex-manager-cli` から OS と CPU に合うビルド済みバイナリを優先起動する形を目指します。開発中は同梱バイナリがない場合に `cargo run --quiet -- ...` へフォールバックします。
