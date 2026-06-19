# Full Feature Completion Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Codex Manager CLIを、保存、状態統合、Codex起動、確認付き操作、設定画面、nvim起動、npm/GitHub配布まで備えた実用TUIへ拡張する。

**Architecture:** 既存の `SessionSnapshot`、`AppState`、`ui` の流れを維持し、永続化、履歴読み取り、操作、外部コマンド起動を小さな専用モジュールに分ける。ファイル書き込みとプロセス起動は境界モジュールに限定し、中心ロジックは純粋関数でテストする。

**Tech Stack:** Rust 2021、ratatui、crossterm、Node.js標準テストランナー、GitHub Actions、npm bin wrapper。

---

## Files

- Create: `src/storage.rs`
- Create: `src/conversation_log.rs`
- Create: `src/codex_history.rs`
- Create: `src/session_merge.rs`
- Create: `src/codex_backend.rs`
- Create: `src/action.rs`
- Create: `src/editor.rs`
- Create: `tests/storage_test.rs`
- Create: `tests/conversation_log_test.rs`
- Create: `tests/codex_history_test.rs`
- Create: `tests/session_merge_test.rs`
- Create: `tests/codex_backend_test.rs`
- Create: `tests/action_test.rs`
- Create: `tests/editor_test.rs`
- Create: `.github/workflows/ci.yml`
- Modify: `src/lib.rs`
- Modify: `src/settings.rs`
- Modify: `src/project_store.rs`
- Modify: `src/manager_log.rs`
- Modify: `src/discovery.rs`
- Modify: `src/app_state.rs`
- Modify: `src/interactive.rs`
- Modify: `src/terminal_runtime.rs`
- Modify: `src/ui_panels.rs`
- Modify: `src/main.rs`
- Modify: `package.json`
- Modify: `bin/codex-manager-cli.js`
- Modify: `README.md`

## Tasks

### Task 1: Storage Root and Safe File Persistence

- [ ] Write failing tests in `tests/storage_test.rs` for resolving `.codex-manager` paths, creating default files, appending JSONL lines, and never touching a real home directory.
- [ ] Run `npm test -- --env=localdev storage_test -- --nocapture` and verify the new tests fail because `storage` does not exist.
- [ ] Create `src/storage.rs` with path resolution, directory creation, default file writing, and append helpers. Add Japanese comments to file-writing functions explaining what they write.
- [ ] Export `storage` from `src/lib.rs`.
- [ ] Run `npm test -- --env=localdev storage_test -- --nocapture` and verify the tests pass.

### Task 2: Settings and Project Registry Parsing

- [ ] Write failing tests in `tests/settings_test.rs` and `tests/project_store_test.rs` for parsing rendered settings, disabling manager suggestions, reading trusted paths, and reading project entries from text.
- [ ] Run `npm test -- --env=localdev settings_test project_store_test -- --nocapture` and verify the new tests fail for missing parsers or fields.
- [ ] Extend `ManagerSettings` with storage root display, backend preference, conversation logging, manager suggestions, and trusted project paths.
- [ ] Add small text parsers in `settings.rs` and `project_store.rs` that accept the current TOML-like output format without adding a new dependency.
- [ ] Run `npm test -- --env=localdev settings_test project_store_test -- --nocapture` and verify the tests pass.

### Task 3: Manager and Conversation Logs

- [ ] Write failing tests in `tests/manager_log_test.rs` and `tests/conversation_log_test.rs` for redaction, JSONL rendering, and appendable conversation events.
- [ ] Run `npm test -- --env=localdev manager_log_test conversation_log_test -- --nocapture` and verify failures for missing conversation log behavior.
- [ ] Create `src/conversation_log.rs` and extend `manager_log.rs` so both share safe escaping and redaction behavior without duplicating sensitive-token rules.
- [ ] Export `conversation_log` from `src/lib.rs`.
- [ ] Run `npm test -- --env=localdev manager_log_test conversation_log_test -- --nocapture` and verify the tests pass.

### Task 4: Codex History Discovery

- [ ] Write failing tests in `tests/codex_history_test.rs` for reading fixture JSONL files, extracting project path, thread id, status, latest two lines, pending action, and timestamps.
- [ ] Run `npm test -- --env=localdev codex_history_test -- --nocapture` and verify failures for missing history reader.
- [ ] Create `src/codex_history.rs` with pure line parsers and a filesystem reader that only reads from a caller-provided directory.
- [ ] Update `src/discovery.rs` to expose a function that accepts process snapshots and history snapshots for tests.
- [ ] Run `npm test -- --env=localdev codex_history_test -- --nocapture` and verify the tests pass.

### Task 5: Session Merge and Queue Accuracy

- [ ] Write failing tests in `tests/session_merge_test.rs`, `tests/app_state_test.rs`, and `tests/queue_test.rs` for merging duplicate sessions, preferring running process data, preserving latest two lines, and keeping queue order time-based.
- [ ] Run `npm test -- --env=localdev session_merge_test app_state_test queue_test -- --nocapture` and verify the merge tests fail.
- [ ] Create `src/session_merge.rs` and use it from `discovery.rs` so process, history, and registered project snapshots become one stable list.
- [ ] Update `AppState` summary to include running, approval, failed, and completed counts.
- [ ] Run `npm test -- --env=localdev session_merge_test app_state_test queue_test -- --nocapture` and verify the tests pass.

### Task 6: Confirmable Actions and Trust Rules

- [ ] Write failing tests in `tests/action_test.rs` for reprompt, launch, interrupt, approval explanation, and blocked untrusted project behavior.
- [ ] Run `npm test -- --env=localdev action_test -- --nocapture` and verify failures for missing action module.
- [ ] Create `src/action.rs` with `ActionRequest`, `ActionPlan`, `ConfirmationLevel`, and trust checks.
- [ ] Update `interactive.rs` so key mappings can return action intentions without executing them.
- [ ] Run `npm test -- --env=localdev action_test interactive_test -- --nocapture` and verify the tests pass.

### Task 7: Codex Backend Command Construction

- [ ] Write failing tests in `tests/codex_backend_test.rs` for `codex --cd <project>`, `codex exec`, backend selection, and app-server placeholder behavior.
- [ ] Run `npm test -- --env=localdev codex_backend_test -- --nocapture` and verify failures for missing backend module.
- [ ] Create `src/codex_backend.rs` with command-plan builders that never invoke a shell. Add an execution function that uses `Command` only after receiving a confirmed plan.
- [ ] Export `codex_backend` from `src/lib.rs`.
- [ ] Run `npm test -- --env=localdev codex_backend_test -- --nocapture` and verify the tests pass.

### Task 8: UI Settings, Help, and Action Preview

- [ ] Write failing tests in `tests/ui_test.rs` and `tests/interactive_test.rs` for settings view, help view, selected queue action preview, and `Main` latest-line display.
- [ ] Run `npm test -- --env=localdev ui_test interactive_test -- --nocapture` and verify failures for missing views or keys.
- [ ] Extend `InteractiveState` with focused view and confirmation state. Add keys for help, settings, launch draft, action preview, and cancel.
- [ ] Update `ui_panels.rs` with compact settings and help views that do not replace the whole layout.
- [ ] Run `npm test -- --env=localdev ui_test interactive_test -- --nocapture` and verify the tests pass.

### Task 9: nvim or EDITOR Launch Plan

- [ ] Write failing tests in `tests/editor_test.rs` for preferring `$EDITOR`, falling back to `nvim`, setting the project directory, and rejecting untrusted paths.
- [ ] Run `npm test -- --env=localdev editor_test -- --nocapture` and verify failures for missing editor module.
- [ ] Create `src/editor.rs` with command-plan construction and a confirmed execution function. Add comments explaining that it starts an external editor in the selected project directory.
- [ ] Export `editor` from `src/lib.rs`.
- [ ] Run `npm test -- --env=localdev editor_test -- --nocapture` and verify the tests pass.

### Task 10: CLI Wiring and Once Mode

- [ ] Write failing tests in `tests/cli_options_test.rs` and `tests/cli_test.rs` for `--data-dir`, `--history-dir`, `--settings`, and safe once-mode rendering.
- [ ] Run `npm test -- --env=localdev cli_options_test cli_test -- --nocapture` and verify failures for missing options.
- [ ] Extend `CliOptions` and `main.rs` to load settings and discovery inputs from explicit paths while preserving the current default behavior.
- [ ] Ensure once mode renders without entering raw terminal mode and without writing user files unless explicitly requested.
- [ ] Run `npm test -- --env=localdev cli_options_test cli_test -- --nocapture` and verify the tests pass.

### Task 11: npm and GitHub Distribution

- [ ] Write failing Node tests in `tests/wrapper.test.mjs` and `tests/ci_workflow.test.mjs` for wrapper binary resolution and CI workflow commands.
- [ ] Run `npm test -- --env=localdev wrapper.test.mjs ci_workflow.test.mjs` and verify failures for missing distribution behavior.
- [ ] Update `bin/codex-manager-cli.js` to resolve a platform binary first and fall back to the current local release path.
- [ ] Update `package.json` files list, publish metadata, and scripts for build and prepack checks.
- [ ] Add `.github/workflows/ci.yml` with Rust, Node, format, clippy, and test steps.
- [ ] Run `npm test -- --env=localdev wrapper.test.mjs ci_workflow.test.mjs` and verify the tests pass.

### Task 12: Documentation and Full Verification

- [ ] Update `README.md` to describe persistence, discovery, safety boundaries, settings, key bindings, nvim launch, and distribution.
- [ ] Run `npm test -- --env=localdev`.
- [ ] Run `cargo fmt --check`.
- [ ] Run `cargo clippy --all-targets -- -D warnings`.
- [ ] Run `git diff --check`.
- [ ] Review `git status --short` and list all changed files for the user.
