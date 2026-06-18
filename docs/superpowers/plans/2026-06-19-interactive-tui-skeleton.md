# Interactive TUI Skeleton Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `--once` なしで起動したときに、終了キーとプロジェクト選択だけを持つ最小の対話TUIを起動する。

**Architecture:** CLI引数の解析、キー入力による選択状態、端末raw modeの制御境界を分離する。テストは純粋関数でふるまいを確認し、端末制御は薄い境界に閉じ込める。

**Tech Stack:** Rust 1.96, ratatui, crossterm, Cargo integration tests, node:test-free npm wrapper.

---

## File Structure

- Create: `src/cli_options.rs`  
  CLI引数を `CliOptions` に変換する純粋関数を置く。
- Create: `src/interactive.rs`  
  対話TUIの選択状態、キー処理、端末ループを置く。
- Modify: `src/main.rs`  
  `--once` は一回描画、通常起動は対話TUIに接続する。
- Modify: `src/app_state.rs`  
  選択中プロジェクトを安全に反映する関数を追加する。
- Modify: `src/ui.rs`  
  管理対象一覧で選択中プロジェクトを見分けられる表示にする。
- Modify: `src/lib.rs`  
  新しいモジュールを公開する。
- Modify: `tests/cli_test.rs`  
  未実装エラーの期待を削除し、CLIオプションの純粋テストへ寄せる。
- Create: `tests/cli_options_test.rs`
- Create: `tests/interactive_test.rs`
- Modify: `tests/ui_test.rs`

## Task 1: CLI Options

- [ ] **Step 1: Write the failing tests**
  - `parse_cli_options` が `--once --no-color --env=localdev` を受理する。
  - `parse_cli_options` が `--env=staging` を拒否する。
  - `parse_cli_options` が `--once` なしの対話起動を受理する。

- [ ] **Step 2: Verify RED**
  - Run: `npm test -- --env=localdev`
  - Expected: FAIL because `codex_manager_cli::cli_options` does not exist.

- [ ] **Step 3: Implement minimal CLI options**
  - `CliOptions { once: bool, no_color: bool }` を返す。
  - `--env=localdev` 以外は拒否する。

- [ ] **Step 4: Verify GREEN**
  - Run: `npm test -- --env=localdev`
  - Expected: PASS for CLI option tests.

## Task 2: Interactive Selection State

- [ ] **Step 1: Write the failing tests**
  - 下方向キーで次のプロジェクトへ移動する。
  - 上方向キーで前のプロジェクトへ移動する。
  - 端で移動しても範囲外にならない。
  - `q` と `Esc` は終了要求を返す。

- [ ] **Step 2: Verify RED**
  - Run: `npm test -- --env=localdev`
  - Expected: FAIL because `codex_manager_cli::interactive` does not exist.

- [ ] **Step 3: Implement pure key handling**
  - `InteractiveState` と `handle_key_event` を追加する。
  - 端末制御に依存しない形で選択状態を更新する。

- [ ] **Step 4: Verify GREEN**
  - Run: `npm test -- --env=localdev`
  - Expected: PASS for interactive state tests.

## Task 3: Selected Project Rendering

- [ ] **Step 1: Write the failing render test**
  - `Main` ではなくプロジェクトが選択された場合、管理対象一覧に選択マーカーが出る。
  - 中央画面のタイトルまたは本文で選択中プロジェクトが分かる。

- [ ] **Step 2: Verify RED**
  - Run: `npm test -- --env=localdev`
  - Expected: FAIL because the renderer does not show the selected project.

- [ ] **Step 3: Implement selected rendering**
  - `AppState` に選択を反映する純粋関数を追加する。
  - `ui.rs` の一覧と中央画面に選択状態を反映する。

- [ ] **Step 4: Verify GREEN**
  - Run: `npm test -- --env=localdev`
  - Expected: PASS for UI tests.

## Task 4: Terminal Loop Boundary

- [ ] **Step 1: Connect main to interactive run**
  - `--once` は既存の一回描画を維持する。
  - `--once` なしは `run_interactive` へ接続する。

- [ ] **Step 2: Keep side effects isolated**
  - raw mode、alternate screen、イベント読み取り、標準出力への描画は `interactive.rs` の端末境界に閉じ込める。
  - 端末の復元はエラー時にも必ず実行する。

- [ ] **Step 3: Full verification**
  - Run: `npm test -- --env=localdev`
  - Run: `cargo fmt --check`
  - Run: `cargo clippy --all-targets -- -D warnings`

## Scope Notes

- この段階では Codex 起動、外部TTY入力、承認操作、nvimモーダルは実装しない。
- 対話TUIの目標は、起動、描画、選択移動、終了の土台を作ることに限定する。
- 端末内の手動操作確認は別途行い、自動テストは純粋関数と一回描画を中心にする。
