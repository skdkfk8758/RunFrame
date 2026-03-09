# Code Review Report

## Steel-Man

This implementation takes a pragmatic approach: enum dispatch over trait objects avoids the `async fn` in trait complexity, `std::sync::Mutex` over `tokio::sync::Mutex` keeps things simple for short-held DB locks, and `Arc<Mutex<Connection>>` enables the connection to be shared across `tokio::spawn` boundaries without fighting Tauri's `State<'_>` lifetime restrictions. For a two-provider system at this project stage, this is close to optimal -- minimal abstraction overhead, clear control flow, and no unnecessary indirection layers.

## Verdict: NEEDS_CHANGES

## Executive Summary

The implementation delivers all 23 planned tasks across 5 phases with solid architectural decisions. The enum dispatch pattern, dual event channels, and Notify-based approval flow are well-structured. However, there are two blocking issues: (1) inconsistent casing of status values in `step:status` events causes the frontend Blocked-status approval UI to never render, and (2) `approve_step`/`reject_step` commands hold the DB connection `MutexGuard` across an `await` point (Tauri desugars the function), which could cause contention. There are also several advisory items around code duplication, missing `spawn_blocking` (planned Task #9), and process group kill robustness.

## Blocking Issues (must fix before completion)

| # | File | Issue | Fix Required |
|---|------|-------|-------------|
| B1 | `src-tauri/src/services/task_runner.rs` (lines 145, 168) | Inconsistent casing in `step:status` event `status` field: Approval branch emits `"Blocked"` and `"Failed"` (capitalized) while all other locations emit `"running"`, `"failed"`, `"done"` (lowercase). The frontend `DetailPanel.tsx` checks `step.status === "Blocked"` which matches the DB-serialized enum variant casing, but the event payload inconsistency indicates a contract ambiguity that will cause bugs when the frontend starts relying on the event `status` field directly. More critically, if any consumer compares event status values, the mixed casing will cause silent failures. | Normalize all `status` values in `StepStatusEvent` to lowercase (`"blocked"`, `"failed"`) to match the existing convention used in all other emission points. Alternatively, use the `StepStatus` enum serialization consistently. |
| B2 | `src-tauri/src/commands/step.rs` (lines 35-56, 67-87) | `approve_step` and `reject_step` acquire `db.conn.lock()` at the top of the function and hold the `MutexGuard` for the entire function body, including the `pending.lock()` call. While this does not cause a deadlock (lock ordering is consistent), it means the DB connection mutex is held while the pending approvals mutex is acquired and the `notify_one()` call is made. Since the `notify_one()` wakes up `TaskRunner` which immediately tries to acquire `conn.lock()`, the TaskRunner will block until `approve_step` returns and drops the conn guard. This creates unnecessary serialization. More importantly, `conn` is a `std::sync::MutexGuard` held across what Tauri compiles as an async function -- if the Tauri runtime suspends this future between lock acquisition and return, it violates `Send` safety for `MutexGuard`. | Drop the `conn` lock before calling `pending.lock()`. Split the function into: (1) acquire conn, do DB writes, drop conn, (2) acquire pending, notify. Use `drop(conn)` or a block scope `{ let conn = ...; /* db ops */ }` before the pending notification section. |

## Advisory Notes (non-blocking improvements)

| # | File | Suggestion |
|---|------|-----------|
| A1 | `src-tauri/src/providers/claude_code.rs`, `codex_cli.rs` | The two provider files are nearly identical (95%+ code duplication). The only differences are the CLI binary name (`"claude"` vs `"codex"`) and the `--print` argument. Extract a shared `fn execute_cli_step(binary: &str, args: &[&str], app, step, processes)` helper function into a common module (e.g., `providers/cli_common.rs`) to eliminate duplication. |
| A2 | `src-tauri/src/services/task_runner.rs` | Plan Task #9 specified wrapping DB operations in `spawn_blocking` to address Tiger T1 (synchronous `conn.lock()` blocking tokio worker threads). This was not implemented. While current DB operations are lightweight single-row UPDATEs, this should be addressed before the system handles concurrent tasks or heavier queries. |
| A3 | `src-tauri/src/services/process_manager.rs` (line 28) | `kill_task_processes` uses `kill` command via `std::process::Command` to send the default signal (SIGTERM). The design document (Tiger T2) specified process group kill via `killpg` or `process_group(0)` to handle grandchild processes. The current implementation only kills the direct child PID, leaving potential zombie grandchild processes from the CLI tools. Consider using `libc::killpg` or at minimum `kill -- -$PID` (process group kill). |
| A4 | `src-tauri/src/services/task_runner.rs` | The `TaskRunner::run` function is 226 lines. While under the 300-line threshold, extracting the approval branch (lines 133-176) and the provider execution branch (lines 82-131) into separate methods would improve readability. |
| A5 | `src-tauri/src/services/task_runner.rs` (line 49) | The task status event emitted when setting the task to Running uses an empty `step_id: String::new()`. This is a semantic mismatch -- the event struct implies a step-level event but is being used for task-level status. Consider either: (a) a separate `task:status` event, or (b) making `step_id` an `Option<String>` in the event struct. |
| A6 | `src/hooks/useTauriEvent.ts` (line 18) | The `useEffect` dependency array only includes `eventName` but not `handler`. If the handler reference changes between renders (which it will unless the caller wraps it in `useCallback`), the effect will use a stale closure. The `DetailPanel.tsx` correctly uses `useCallback`, but `TerminalPanel.tsx` also uses `useCallback` with `[addTerminalLog]` -- this is correct but fragile. Consider adding a `useRef` for the handler inside `useTauriEvent` to always call the latest handler without re-subscribing. |
| A7 | `src/lib/query/mutations.ts` (lines 92-97) | `setupRealtimeInvalidation` calls `listen()` but never stores or returns the unlisten function. This creates a listener that can never be cleaned up. While in practice this is called once in `App.tsx` and lives for the app lifetime, it is technically a resource leak. Return the unlisten promise and store it, or document that this is intentional for app-lifetime listeners. |
| A8 | `src-tauri/src/services/task_runner.rs` | There is no guard to check if the task is already Running or Cancelled at the start of `TaskRunner::run()`. If `run_task` is called twice quickly for the same task_id, two concurrent TaskRunner instances could execute the same steps simultaneously. Add a status check at the beginning: if task status is not Queued/Pending, return early with an error. |

## Architecture Assessment

The implementation matches the planned A+C hybrid architecture well:

**ProviderKind enum dispatch** -- Correctly replaces `ProviderTrait` with enum-based dispatch, avoiding `async fn` in trait object safety issues. The `resolve_provider` factory function provides clean provider resolution. This matches Plan Task #4 precisely.

**TaskRunner orchestrator** -- Implements sequential step execution with proper state transitions (Pending -> Running -> Done/Failed). The `tokio::spawn` pattern in `run_task` correctly clones `AppHandle` and uses `app.state::<T>()` inside the spawned future, exactly as specified in Plan Task #10.

**Process management** -- The `RunningProcesses` type uses `task_id -> HashMap<step_id, pid>` two-level structure as specified. The `cancel_task` correctly kills processes before state transition (Plan Task #14, Finding F3).

**Approval flow** -- `tokio::sync::Notify` based wait/resume works as designed. The reject sequence (DB Failed -> Notify -> TaskRunner re-reads -> detects Failed -> exits) matches Plan Task #18 and Finding F4.

**Event design** -- Dual events (`step:output` for streaming, `step:status` for state transitions) match the design document Section 4.5.

**Frontend** -- `useTauriEvent` hook, `terminalLogs` with 10K line buffer, auto-scroll with manual scroll detection, and approval UI in DetailPanel all match Plan Tasks #19-23.

**Database change** -- `Mutex<Connection>` to `Arc<Mutex<Connection>>` is the minimal change needed to share the connection across `tokio::spawn` boundaries. This is architecturally sound.

**Module boundaries** -- Provider modules depend only on models and error types. Services depend on providers and database. Commands depend on services. No circular dependencies detected.

## Verification Drift Assessment

| Changed File | Corresponding Test | Status |
|-------------|-------------------|--------|
| `src-tauri/src/providers/mod.rs` | Inline `#[cfg(test)]` module (3 tests) | Covered: resolve_provider tests |
| `src-tauri/src/providers/traits.rs` | None | No tests needed (pure data struct) |
| `src-tauri/src/providers/claude_code.rs` | None | Not covered -- requires CLI binary, integration test scope |
| `src-tauri/src/providers/codex_cli.rs` | None | Not covered -- requires CLI binary, integration test scope |
| `src-tauri/src/services/task_runner.rs` | None | Not covered -- requires Tauri AppHandle, integration test scope |
| `src-tauri/src/services/approval.rs` | Inline `#[cfg(test)]` module (1 tokio test) | Covered: wait_and_notify lifecycle |
| `src-tauri/src/services/process_manager.rs` | Inline `#[cfg(test)]` module (4 tests) | Covered: constructors, kill empty, kill removes entry |
| `src-tauri/src/error.rs` | Inline `#[cfg(test)]` module (3 tests) | Covered: new error variants |
| `src-tauri/src/models/step.rs` | None | Trivial change (PartialEq derive) |
| `src-tauri/src/database/repository/step_repository.rs` | None | Not covered -- `update_step_result` has no unit test |
| `src-tauri/src/commands/task.rs` | None | Not covered -- requires Tauri runtime |
| `src-tauri/src/commands/step.rs` | None | Not covered -- requires Tauri runtime |
| `src-tauri/src/database/mod.rs` | None | Trivial change (Arc wrapping) |
| `src-tauri/src/lib.rs` | None | Configuration only |
| `src-tauri/Cargo.toml` | N/A | Dependency only |
| `src/hooks/useTauriEvent.ts` | No frontend tests exist | Not covered |
| `src/lib/store/uiStore.ts` | No frontend tests exist | Not covered |
| `src/components/layout/TerminalPanel.tsx` | No frontend tests exist | Not covered |
| `src/components/layout/DetailPanel.tsx` | No frontend tests exist | Not covered |
| `src/lib/query/mutations.ts` | No frontend tests exist | Not covered |
| `src/App.tsx` | No frontend tests exist | Not covered |

Note: The project has no frontend test infrastructure. Backend tests exist as inline `#[cfg(test)]` modules in individual files. Coverage is reasonable for unit-testable components; integration-level components (TaskRunner, commands) require Tauri runtime and are appropriately left to manual verification.

## Positive Observations

1. **Approval flow design is elegant**: The `Notify`-based wait/resume mechanism with DB re-read after wake-up is a clean solution to the approve/reject signaling problem. The test in `approval.rs` validates the full lifecycle correctly.

2. **Process management is well-structured**: The `task_id -> HashMap<step_id, pid>` two-level map correctly addresses the Finding F2 issue. The `kill_task_processes` function properly removes the entry after killing, preventing stale references.

3. **Frontend terminal implementation is thoughtful**: The 10,000-line ring buffer prevents memory leaks, auto-scroll with manual scroll detection (50px threshold) is good UX, and stdout/stderr color differentiation (green/red) follows terminal conventions.

4. **Error handling cascade is correct**: When a step fails, the TaskRunner properly: (a) updates step status to Failed, (b) saves the error in step result, (c) updates task status to Failed, (d) emits status events, and (e) returns the error. The catch-all error handler in `run_task`'s `tokio::spawn` ensures the task is marked Failed even on unexpected errors.

5. **Event architecture separation**: The dual `step:output` / `step:status` event design cleanly separates high-frequency streaming data from state transition signals, allowing the frontend to handle them independently with different update strategies.

6. **Minimal dependency additions**: Only `tokio` with specific features was added, leveraging Tauri 2's existing runtime. No `async-trait` crate was needed thanks to the enum dispatch pattern.
