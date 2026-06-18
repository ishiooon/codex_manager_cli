# Practical MVP Completion Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 対話TUIを、横断状態を見て、プロジェクト詳細を確認し、キュー項目の次アクション下書きと設定/ログの土台まで扱える実用MVPにする。

**Architecture:** 実Codexへの入力送信はまだ行わず、表示、選択、下書き、永続化の土台を純粋関数中心で実装する。端末制御は既存の `terminal_runtime` に留め、UIは `AppState` と小さな表示用関数だけを見る。

**Tech Stack:** Rust 1.96, ratatui, crossterm, Cargo integration tests, node:test-free npm wrapper.

---

## File Structure

- Create: `src/settings.rs`  
  全体モード、おすすめプロンプト有効状態、保存用テキスト表現を扱う。
- Create: `src/project_store.rs`  
  管理対象プロジェクトの重複排除と保存用テキスト表現を扱う。
- Create: `src/manager_log.rs`  
  管理ログとして保存するイベント行を生成する。
- Modify: `src/app_state.rs`  
  キュー選択位置、選択中キュー、プロジェクト別セッションを扱う。
- Modify: `src/interactive.rs`  
  キュー選択用の左右移動と、再プロンプト下書き表示用コマンドを追加する。
- Modify: `src/ui.rs`  
  `Main` と `Project Detail` を分け、横断キューに選択マーカーと下書き情報を表示する。
- Modify: `src/terminal_runtime.rs`  
  対話状態からキュー選択位置も `AppState` に反映する。
- Modify: `README.md`  
  実用MVPの範囲と操作キーを明記する。
- Test: `tests/app_state_test.rs`, `tests/interactive_test.rs`, `tests/ui_test.rs`
- Create: `tests/settings_test.rs`
- Create: `tests/project_store_test.rs`
- Create: `tests/manager_log_test.rs`

## Task 1: Project Detail View

- [ ] **Step 1: Write the failing tests**
  - `select_project_by_index` で `api` を選ぶと、`selected_project_sessions` が `api` のセッションだけになる。
  - UIが `Project Detail: api` と対象セッションの最新行を表示する。

- [ ] **Step 2: Verify RED**
  - Run: `npm test -- --env=localdev`
  - Expected: FAIL because project detail state and rendering do not exist.

- [ ] **Step 3: Implement minimal detail state and renderer**
  - `AppState` に `selected_project_sessions` を追加する。
  - `Main` 選択時は全体表示、プロジェクト選択時は対象プロジェクトだけを表示する。

## Task 2: Queue Selection and Reprompt Draft

- [ ] **Step 1: Write the failing tests**
  - キュー選択位置を指定すると該当キュー項目を取得できる。
  - `Tab` と `BackTab` でキュー選択位置が範囲内で移動する。
  - 再プロンプト可能な失敗/完了項目では下書きテキストが表示される。

- [ ] **Step 2: Verify RED**
  - Run: `npm test -- --env=localdev`
  - Expected: FAIL because queue selection and draft rendering do not exist.

- [ ] **Step 3: Implement queue selection**
  - `InteractiveState` に `selected_queue_index` を追加する。
  - `InteractiveCommand::ShowRepromptDraft` を追加し、`Enter` で下書きを表示する。
  - UIには送信ではなく「下書き」と明記する。

## Task 3: Project Store, Settings, and Manager Log Foundation

- [ ] **Step 1: Write the failing tests**
  - 管理対象プロジェクトはパス単位で重複排除できる。
  - プロジェクト一覧は保存用テキスト表現に変換できる。
  - 既定設定は半自動、おすすめプロンプト有効。
  - 設定は安全なテキスト表現に変換できる。
  - 管理ログは秘密情報を含めず、状態要約イベントをJSONL風の1行にできる。

- [ ] **Step 2: Verify RED**
  - Run: `npm test -- --env=localdev`
  - Expected: FAIL because settings and manager log modules do not exist.

- [ ] **Step 3: Implement minimal project store, settings and manager log**
  - 外部ファイルへ書き込む関数はまだ作らず、保存前の内容生成だけを実装する。
  - 将来 `~/.codex-manager` に書く境界を差し込める型にする。

## Task 4: Documentation and Verification

- [ ] **Step 1: Update README**
  - 操作キー、実用MVPの範囲、未実装の危険操作を明記する。

- [ ] **Step 2: Run full verification**
  - Run: `npm test -- --env=localdev`
  - Run: `cargo fmt --check`
  - Run: `cargo clippy --all-targets -- -D warnings`
  - Run: `git diff --check`

## Scope Notes

- この段階では外部TTYへの入力送信、Codex新規起動、app-server通信、承認応答、nvimモーダルは実装しない。
- キュー操作は「次に送るプロンプトの下書きを見せる」までに限定する。
- 永続化は安全なテキスト生成までとし、実ファイル書き込みは次の権限設計フェーズで扱う。
