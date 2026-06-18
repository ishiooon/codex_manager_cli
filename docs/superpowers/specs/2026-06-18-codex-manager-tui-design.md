# Codex Manager TUI 設計書

作成日: 2026-06-18

## 目的

複数プロジェクトで並行稼働している Codex CLI の状態を横断的に把握し、必要な承認、追加指示、失敗後の再開、完了後の次工程を一つの TUI から扱えるようにする。

このアプリケーションは Codex app の思想を CLI 利用者向けに整理し、既存の起動中 Codex も第一級の管理対象として扱う。新規起動分は可能な限り app-server 管理へ寄せ、既存外部TTYは検出、状態推定、追加プロンプト、承認入力を制限付きで扱う。

## 基本方針

- 実装本体は Rust と ratatui で作る。
- 配布は GitHub Release と npm パッケージを併用し、`npx codex-manager-cli` で起動できるようにする。
- npm パッケージは OS と CPU に合うビルド済みバイナリを呼び出す薄いラッパーにする。
- macOS と Linux を初回から対応対象にする。Windows は初回対象外とする。
- `tmux` は初回要件に含めない。将来 `TerminalBackend` として差し込める境界だけ残す。
- `nvim` モーダル起動は別機能として扱い、この設計書の初回範囲から外す。

## 画面構成

```text
┌──────────────────────── Manager Codex ────────────────────────┬──── 横断キュー ────┐
│ 横断要約・優先順位・おすすめプロンプト・モード切替             │ 時間順イベント       │
├────────────── 管理対象 ──────────────┬──────── 中央画面 ─────────┤ 承認/完了/失敗      │
│ Main                                  │ Main: 実行中一覧 + 最新2行│ 再プロンプト導線    │
│ Project A                             │ Project: 個別画面         │                     │
│ Project B                             │                           │                     │
└───────────────────────────────────────┴─────────────────────────┴─────────────────────┘
```

### Manager Codex 領域

左上には管理用 Codex を表示する。管理 Codex は通常の Codex セッションとして残し、アプリ側には `thread_id`、状態要約、提案、採用または却下の結果、設定スナップショットへの参照を保存する。

管理 Codex は次を補助する。

- 横断状態の要約
- 優先順位の提案
- 失敗、停止、完了後の次プロンプト候補の提案
- 半自動モードと自動寄りモードの運用補助

### 管理対象一覧

左下には管理対象を表示する。先頭に `Main` を固定し、その下に管理対象プロジェクトを並べる。

管理対象プロジェクトは次の二つから構成する。

- Codex の履歴、状態DB、プロセス検出から自動発見した候補
- ユーザーが明示登録したプロジェクト

自動発見された候補は、TUI 上で管理対象へ昇格できる。

### 中央画面

中央画面には `Main` と `Project Detail` を表示する。

`Main` は横断監視用のホーム画面である。

- 実行中 Codex 一覧
- 状態: `running`、`waiting_approval`、`waiting_input`、`completed`、`failed`、`idle`
- 最新出力2行程度
- 対象プロジェクト
- thread id
- PID と TTY
- 管理種別: `app_server`、`managed_pty`、`external_tty`、`history_only`

`Project Detail` は選択中プロジェクトの詳細画面である。

- TUI から起動した Codex は内蔵PTYで実画面を表示して操作する。
- app-server 管理のセッションはイベントと履歴を表示する。
- 任意の外部TTYで画面取得できない場合は、セッション履歴、状態DB、プロセス情報、最新イベントの合成表示にフォールバックする。

### 横断キュー

右側にはプロジェクト横断のイベントキューを表示する。並び順は基本的に発生時刻順とする。

対象イベントは次とする。

- 承認待ち
- ユーザー入力待ち
- 作業完了
- 失敗
- 停止
- 長時間無応答
- 管理 Codex の提案

承認待ちと入力待ちは見落としにくい表示にする。完了、失敗、停止イベントにも、追加プロンプトを送る操作を用意する。

## アーキテクチャ

```text
codex-manager
├─ ui
│  ├─ layout
│  ├─ keymap
│  └─ widgets
├─ discovery
│  ├─ codex_state
│  ├─ process_scan
│  └─ project_registry
├─ codex
│  ├─ app_server_client
│  ├─ session_model
│  └─ manager_agent
├─ terminal
│  ├─ managed_pty
│  ├─ external_tty
│  └─ backend_trait
├─ queue
│  ├─ event_normalizer
│  ├─ prompt_suggest
│  └─ action_policy
├─ store
│  ├─ config
│  ├─ projects
│  └─ manager_log
└─ packaging
   └─ npm-wrapper
```

`discovery` は既存 Codex の発見を担当する。`codex` は app-server との JSON-RPC 通信、Codex thread の内部表現、管理 Codex への状態投入を担当する。`terminal` は TUI 管理PTY、外部TTY、将来の tmux などの端末バックエンド差分を閉じ込める。

## データ流れ

入力情報は四系統とする。

```text
Codex app-server ── thread/list, turn/start, approval request, events
~/.codex DB/JSONL ── threads, cwd, session_meta, latest items
OS process/TTY ── pid, ppid, tty, command, alive/dead
codex-manager store ── projects, modes, trust, manager logs
```

これらを `SessionSnapshot` に正規化する。

`SessionSnapshot` は次を持つ。

- project
- thread_id
- pid
- tty
- backend
- status
- latest_lines
- pending_action
- last_updated

UI は `SessionSnapshot` だけを見る。これにより app-server 管理、管理PTY、外部TTY、履歴のみのセッションを同じ画面で扱える。

## 権限モデル

モードは二段階で管理する。

- 全体モード: `半自動` または `自動寄り`
- プロジェクト別モード: 全体モードの上書き

常に承認必須の操作は次とする。

- 外部TTYへの初回接続
- 外部TTYへの入力送信
- 権限拡張
- 外部通信
- 破壊的操作
- 信頼設定の保存

半自動モードでは、管理 Codex の提案は表示のみとし、追加プロンプト、承認応答、Codex 起動はユーザー確認後に実行する。

自動寄りモードでは、信頼済みプロジェクトの低リスク追加プロンプトを自動候補にできる。ただし単純な yes/no 承認は自動化しない。右側キューでユーザー判断を求める。

外部TTYは `一時接続` と `信頼済み接続` を分ける。一時接続では PID、TTY、推定プロジェクトを表示して、その場で許可する。信頼保存した場合のみ、次回以降の同一プロジェクトに対する追加プロンプトと承認入力を許可する。中断キーは自動送信しない。

## おすすめプロンプト

おすすめプロンプトはキュー項目の発生時に生成する。ただし単純な yes/no 承認待ちでは生成しない。

生成対象は次とする。

- 失敗
- 停止
- 長時間無応答
- 完了後に次工程が明確なイベント
- 管理 Codex が横断状況から必要と判断した追加入力

おすすめプロンプト機能は、全体設定とプロジェクト別設定で無効化できる。

## 永続化

永続データは `~/.codex-manager/` に保存する。

```text
~/.codex-manager/
  config.toml
  projects.toml
  trust.toml
  manager/
    current-thread.json
  logs/
    manager-YYYY-MM-DD.jsonl
  snapshots/
    state-YYYY-MM-DDTHHMMSSZ.json
```

`config.toml` は全体モード、UI設定、おすすめプロンプト有効無効、Codex app-server 接続設定を持つ。

`projects.toml` は明示登録プロジェクト、自動発見から昇格したプロジェクト、表示名、プロジェクト別モードを持つ。

`trust.toml` は外部TTY入力を許可したプロジェクト単位の信頼設定を持つ。

管理 Codex の会話本文は Codex の通常セッションに残す。アプリ側は `manager/current-thread.json` に管理 Codex の `thread_id` と最終利用日時を保存し、ログには参照IDを残す。

## 管理ログ

`manager-YYYY-MM-DD.jsonl` には次を残す。

- 状態要約
- 管理 Codex の提案要約
- ユーザーが採用または却下した判断
- 送信した追加プロンプトの要約
- 全体モードの変更
- プロジェクト別モードの変更
- おすすめプロンプト機能の切替
- 外部TTY接続の一時許可、信頼保存、解除

秘密情報らしい値、長大なコマンド出力、認証トークン、環境変数の中身は保存しない。状態スナップショットも、プロジェクト名、thread id、PID、TTY、状態、最新2行程度に限定する。

## 操作フロー

### 起動

1. `~/.codex-manager` の設定を読む。
2. `~/.codex` の状態DBと JSONL から既存セッションを読む。
3. OS プロセスと TTY から実行中 Codex を検出する。
4. app-server へ接続または起動する。
5. `SessionSnapshot` へ正規化して Main 画面と右キューを描画する。

### プロジェクト追加

1. 自動発見された候補を左の一覧に表示する。
2. ユーザーが管理対象に昇格する。
3. `projects.toml` に保存する。
4. ユーザーがプロジェクト別の動作を望む場合は、プロジェクト別モードを設定する。

### Codex 起動

1. プロジェクトを選ぶ。
2. TUI から新規 Codex を起動する。
3. 内蔵PTYまたは app-server 管理として登録する。
4. Main と Project Detail に反映する。

### 右キュー操作

1. 承認待ち、完了、失敗、停止、入力待ちを時間順に表示する。
2. 選択すると詳細と操作候補を表示する。
3. おすすめプロンプト機能が有効な場合は、管理 Codex のおすすめプロンプトを表示する。
4. ユーザー確認後に追加プロンプトまたは承認入力を送る。

## テスト方針

テストは実装前に作る。実装詳細ではなく振る舞いを検証する。

単体テスト対象は次とする。

- `SessionSnapshot` 正規化
- キュー生成
- おすすめプロンプト抑制
- 権限判定
- ログ保存時のマスク
- macOS と Linux のプロセス行パース
- TUI 状態遷移

`~/.codex` と実際の Codex セッションは単体テストで変更しない。fixture と一時ディレクトリを使う。実 Codex 起動や app-server 通信は統合テストに分ける。

## 初回範囲外

- nvim 大型モーダル
- tmux 前提の画面取り込み
- Windows 対応
- 監査ログ級の詳細なコマンド出力保存
- 外部TTYへの中断キー自動送信

## 採用する設計判断

- 既存 Codex 検出を主要機能として扱う。
- 操作精度が必要なものは app-server 管理へ寄せる。
- 任意外部TTYは制限付きで扱う。
- TUI 起動分は管理PTYまたは app-server 管理にする。
- 管理 Codex の会話本文は Codex セッションへ残し、アプリ側は参照と要約を保存する。
