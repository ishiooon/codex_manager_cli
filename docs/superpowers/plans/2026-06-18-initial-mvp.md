# Codex Manager TUI Initial MVP Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 複数の Codex CLI セッションを一覧し、最新状態と横断キューを確認できる初回 TUI を作る。

**Architecture:** Rust の純粋関数で `SessionSnapshot` とキューを組み立て、副作用はプロセス走査、端末描画、CLI 起動境界へ閉じ込める。TUI は ratatui の `Frame` 描画関数として実装し、テストでは `TestBackend` の内容を検証する。

**Tech Stack:** Rust 1.96, ratatui, crossterm, node:test-free npm wrapper, Cargo integration tests.

---

## File Structure

- Create: `Cargo.toml`  
  Rust crate、binary、dependencies、dev profile を定義する。
- Create: `src/lib.rs`  
  公開モジュールを集約する。
- Create: `src/main.rs`  
  CLI 引数を読み、`--once` の一回描画と通常 TUI 起動を分ける。
- Create: `src/session.rs`  
  Codex セッションを `SessionSnapshot` に正規化する純粋関数を置く。
- Create: `src/queue.rs`  
  セッション状態から横断キューを生成する純粋関数を置く。
- Create: `src/process_scan.rs`  
  `ps` 出力の純粋パーサーと、実際に `ps` を呼ぶ境界関数を分ける。
- Create: `src/app_state.rs`  
  Main 画面用の状態を構築する純粋関数を置く。
- Create: `src/ui.rs`  
  ratatui で Manager Codex、管理対象、中央 Main、横断キューを描画する。
- Create: `bin/codex-manager-cli.js`  
  npm の `bin` から Rust バイナリを起動する薄いラッパー。
- Create: `scripts/test-localdev.sh`  
  `--env=localdev` を必須にして `cargo test` を実行する。
- Create: `package.json`  
  `npx codex-manager-cli` の入口と `npm test -- --env=localdev` を定義する。
- Create: `tests/session_test.rs`
- Create: `tests/queue_test.rs`
- Create: `tests/process_scan_test.rs`
- Create: `tests/ui_test.rs`
- Modify: `README.md`

## Task 1: Test Harness and Session Snapshot

**Files:**
- Create: `Cargo.toml`
- Create: `src/lib.rs`
- Create: `src/session.rs`
- Create: `tests/session_test.rs`
- Create: `scripts/test-localdev.sh`
- Create: `package.json`

- [ ] **Step 1: Write the failing test**

```rust
use codex_manager_cli::session::{
    create_session_snapshot, BackendKind, SessionInput, SessionStatus,
};

#[test]
fn running_codex_process_becomes_main_snapshot() {
    let snapshot = create_session_snapshot(SessionInput {
        project_path: Some("/repo/app".into()),
        thread_id: Some("thread-1".into()),
        pid: Some(123),
        tty: Some("ttys001".into()),
        backend: BackendKind::ExternalTty,
        status: SessionStatus::Running,
        latest_lines: vec!["checking files".into(), "running tests".into()],
        pending_action: None,
        last_updated: Some("2026-06-18T12:00:00Z".into()),
    });

    assert_eq!(snapshot.project_name, "app");
    assert_eq!(snapshot.status, SessionStatus::Running);
    assert_eq!(snapshot.latest_lines, vec!["checking files", "running tests"]);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `npm test -- --env=localdev`  
Expected: FAIL because the Rust crate and `create_session_snapshot` do not exist.

- [ ] **Step 3: Implement minimal harness**

Create the crate, localdev test script, and `create_session_snapshot` with path-derived project names.

- [ ] **Step 4: Run test to verify it passes**

Run: `npm test -- --env=localdev`  
Expected: PASS for `running_codex_process_becomes_main_snapshot`.

## Task 2: Queue Normalization

**Files:**
- Create: `src/queue.rs`
- Modify: `src/lib.rs`
- Test: `tests/queue_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
use codex_manager_cli::queue::{create_queue_items, QueueKind, QueueOptions};
use codex_manager_cli::session::{
    create_session_snapshot, BackendKind, SessionInput, SessionStatus,
};

#[test]
fn approval_and_input_waits_are_urgent_queue_items() {
    let approval = create_session_snapshot(SessionInput {
        project_path: Some("/repo/api".into()),
        thread_id: Some("thread-a".into()),
        pid: Some(10),
        tty: Some("ttys010".into()),
        backend: BackendKind::AppServer,
        status: SessionStatus::WaitingApproval,
        latest_lines: vec!["needs permission".into()],
        pending_action: Some("yes_no_approval".into()),
        last_updated: Some("2026-06-18T12:00:00Z".into()),
    });

    let items = create_queue_items(&[approval], QueueOptions { suggestions_enabled: true });

    assert_eq!(items[0].kind, QueueKind::Approval);
    assert!(items[0].urgent);
    assert!(items[0].suggested_prompt.is_none());
}
```

- [ ] **Step 2: Implement queue creation**

Map `WaitingApproval`, `WaitingInput`, `Completed`, `Failed`, and `Stalled` into queue items. Keep simple yes/no approvals from generating suggested prompts.

- [ ] **Step 3: Run focused tests**

Run: `npm test -- --env=localdev queue`

## Task 3: Process Discovery Parser

**Files:**
- Create: `src/process_scan.rs`
- Modify: `src/lib.rs`
- Test: `tests/process_scan_test.rs`

- [ ] **Step 1: Write failing parser tests**

Use sample `ps` output containing `codex --cd /repo/app` and a non-Codex row. Assert that only Codex rows are returned with pid, tty, command, and inferred project path.

- [ ] **Step 2: Implement pure parser**

Implement `parse_codex_processes(ps_output: &str) -> Vec<CodexProcess>` without executing a command.

- [ ] **Step 3: Add command boundary**

Implement `scan_codex_processes()` with `std::process::Command`; this is the only function in the file that runs `ps`.

## Task 4: App State and ratatui Main View

**Files:**
- Create: `src/app_state.rs`
- Create: `src/ui.rs`
- Modify: `src/lib.rs`
- Test: `tests/ui_test.rs`

- [ ] **Step 1: Write failing render tests**

Use ratatui `TestBackend` and assert the buffer contains `Manager Codex`, `Main`, project names, latest two lines, and queue labels.

- [ ] **Step 2: Implement app state builder**

Create `create_app_state(sessions, options)` with a fixed `Main` project entry and time-order queue.

- [ ] **Step 3: Implement renderer**

Draw three zones: top-left Manager Codex, lower-left project list plus selected Main view, and right queue. Avoid decorative excess; use dense operational layout.

## Task 5: CLI and npm Wrapper

**Files:**
- Create: `src/main.rs`
- Create: `bin/codex-manager-cli.js`
- Modify: `package.json`
- Test: `tests/ui_test.rs`

- [ ] **Step 1: Write failing CLI behavior test**

Run `cargo run -- --once --no-color --env=localdev` and expect a single rendered screen containing `Manager Codex` and `横断キュー`.

- [ ] **Step 2: Implement CLI**

Support `--once`, `--no-color`, and `--env=localdev`. In `--once`, scan processes, normalize snapshots, render once, and exit.

- [ ] **Step 3: Implement npm wrapper**

Resolve `target/release/codex-manager-cli` first, then fall back to `cargo run --` for local development.

## Task 6: Documentation and Verification

**Files:**
- Modify: `README.md`

- [ ] **Step 1: Document commands**

Document `npm test -- --env=localdev`, `cargo run -- --once --no-color --env=localdev`, and future `npx codex-manager-cli`.

- [ ] **Step 2: Run full verification**

Run: `npm test -- --env=localdev`  
Run: `cargo run -- --once --no-color --env=localdev`

- [ ] **Step 3: Review changed files**

Run: `git diff --stat` and `git status --short --branch`. Do not stage, commit, or push unless the user explicitly requests it.

## Scope Notes

- `nvim` modal, tmux backend, app-server JSON-RPC write operations, and automatic external TTY approval sending remain outside this first implementation.
- The first TUI focuses on a reliable Main view and queue foundation that later features can reuse.
- The previous Node-only implementation plan was replaced because Rust is now available locally.
