# Feature: Build Execution Monitoring System

## Feature Description

A comprehensive build task execution monitoring system that tracks progress, detects failures, logs execution metrics, and provides real-time status updates for build operations within shard sessions. The system will capture detailed metrics including execution duration, resource consumption (CPU/memory), step-by-step progress, and maintain historical execution records for performance analytics. The monitoring system will integrate seamlessly with the existing health monitoring infrastructure and provide both real-time progress indicators and historical analysis capabilities.

This feature extends Shards' session management capabilities to include deep visibility into build processes, enabling developers and AI agents to understand build performance patterns, identify bottlenecks, and maintain a comprehensive audit trail of all build activities across isolated development environments.

## User Story

As a developer or AI agent managing multiple shards
I want to monitor build execution progress, track metrics, and analyze historical performance
So that I can quickly identify build failures, understand performance bottlenecks, and maintain visibility into development activities across all active sessions

## Problem Statement

Currently, Shards tracks session lifecycle and process health but lacks visibility into build execution specifics:

1. **No Build Progress Tracking**: Users cannot see real-time progress when builds are running (e.g., cargo test, cargo build)
2. **No Failure Detection**: Build failures are not automatically detected or logged with context
3. **No Performance Metrics**: Resource consumption during builds (CPU, memory, duration) is not tracked
4. **No Historical Analysis**: No persistent record of build outcomes or performance trends over time
5. **Limited Integration**: Health monitoring doesn't consider build status when determining shard health
6. **Manual Inspection Required**: Users must manually check terminal output to understand build status

This creates a blind spot in the development workflow, especially critical when managing multiple parallel AI agent sessions where build failures can block progress silently.

## Solution Statement

Implement a dedicated build execution monitoring module that:

1. **Captures Build Execution**: Intercepts and monitors cargo commands (test, build, check, etc.) via process tracking
2. **Real-Time Progress**: Displays live progress indicators using indicatif progress bars for terminal output
3. **Metrics Collection**: Records execution duration, resource usage (CPU/memory), exit codes, and step-by-step timing
4. **Persistent History**: Stores build execution records as JSON files in `~/.shards/builds/<session_id>/` directory
5. **Event Logging**: Integrates with existing tracing infrastructure to emit structured build events
6. **Health Integration**: Extends health monitoring to include last build status and metrics
7. **Query Interface**: Provides CLI commands to query build history, analyze trends, and export reports

The solution follows Shards' established patterns: modular error handling (thiserror), atomic file I/O, Serde serialization, RFC3339 timestamps, and hierarchical configuration.

## Relevant Files

### Existing Files to Extend

**Session Management:**
- `src/sessions/types.rs:1-174`
  - Extend `Session` struct with build-related fields: `last_build_id`, `build_history_path`
  - Add backward-compatible serde defaults for new optional fields
  - Integration point for linking sessions to their build records

- `src/sessions/handler.rs` (full file)
  - Add hooks to initialize build tracking when creating new sessions
  - Update session save operations to persist build references
  - Integration point for build lifecycle events (start/stop session)

**Health Monitoring:**
- `src/health/types.rs:1-42`
  - Extend `HealthMetrics` with optional `last_build_status` and `last_build_duration_ms` fields
  - Add build-aware status calculation to health determination logic
  - Integration point for displaying build status in health output

- `src/health/handler.rs` (full file)
  - Update health calculations to consider recent build failures
  - Query latest build execution when computing shard health
  - Add build metrics to health output summaries

**Process Monitoring:**
- `src/process/types.rs:1-50`
  - Reference existing `ProcessInfo` and `ProcessMetrics` for resource tracking
  - Leverage `Pid` wrapper and process validation patterns
  - Used for capturing CPU/memory metrics during build execution

- `src/process/operations.rs` (full file)
  - Use `get_process_metrics()` for real-time resource tracking during builds
  - Leverage process detection patterns for identifying cargo processes
  - Integration point for monitoring spawned build processes

**Core Infrastructure:**
- `src/core/logging.rs` (full file)
  - Extend event schema with build-specific events: `build.started`, `build.step_completed`, `build.finished`, `build.failed`
  - Emit structured logs with correlation IDs linking events to sessions and builds
  - Integration point for observability and debugging

- `src/core/errors.rs` (full file)
  - Reference existing error patterns (thiserror derive macros)
  - Model for creating `BuildExecutionError` enum with context-rich variants
  - Integration point for error propagation and handling

**Configuration:**
- `src/core/config.rs` (full file)
  - Add `[build]` section to configuration schema for monitoring settings
  - Add fields: `history_retention_days`, `track_metrics`, `progress_indicators`, `auto_monitor_cargo`
  - Integration point for user customization of build monitoring behavior

**CLI Commands:**
- `src/cli/commands.rs` (full file)
  - Add new command handlers: `build-history`, `build-status`, `build-analytics`
  - Integration point for exposing build monitoring functionality to users
  - Reference existing command patterns (list, info, health)

- `src/cli/app.rs` (full file)
  - Register new build subcommands with clap
  - Define command-line argument structure for build monitoring commands
  - Integration point for CLI interface definition

- `src/cli/table.rs` (full file)
  - Add table formatting functions for build history and analytics output
  - Create visual representations of build metrics and timelines
  - Integration point for human-readable output display

### New Files

**Core Build Module (`src/build/`):**

- `src/build/types.rs` (new)
  - Define `BuildExecution` struct: id, session_id, build_type, status, timestamps, duration, exit_code
  - Define `BuildStep` struct: name, status, start_time, end_time, duration_ms, output_summary
  - Define `BuildMetrics` struct: cpu_usage_percent, memory_usage_mb, peak_memory_mb, io_wait_ms
  - Define `BuildStatus` enum: Queued, Running, Success, Failed, Timeout, Cancelled
  - Define `BuildType` enum: CargoTest, CargoBuild, CargoCheck, CargoClippy, Custom(String)
  - Define `BuildHistory` struct: session_id, executions: Vec<BuildExecution>, total_count, success_rate
  - Define `BuildAnalytics` struct: aggregated metrics, failure patterns, performance trends

- `src/build/operations.rs` (new)
  - `save_build_execution_to_file(execution: &BuildExecution, dir: &Path) -> Result<(), BuildError>`
    - Atomic JSON write pattern (temp file → rename)
    - Creates timestamped files: `<session_id>_<timestamp>.json`
  - `load_build_history(session_id: &str, dir: &Path) -> Result<Vec<BuildExecution>, BuildError>`
    - Batch loads all build records for a session
    - Sorts by timestamp descending (most recent first)
  - `query_build_executions(session_id: Option<&str>, limit: usize, status_filter: Option<BuildStatus>) -> Result<Vec<BuildExecution>, BuildError>`
    - Flexible query interface with filtering
  - `cleanup_old_build_records(retention_days: u64, dir: &Path) -> Result<usize, BuildError>`
    - Removes records older than retention threshold
  - `calculate_build_analytics(executions: &[BuildExecution]) -> BuildAnalytics`
    - Aggregate statistics: avg duration, success rate, failure patterns

- `src/build/handler.rs` (new)
  - `start_build_monitoring(session: &Session, build_type: BuildType, command: &str) -> Result<BuildExecution, BuildError>`
    - Initializes build tracking, captures start timestamp, creates execution record
  - `monitor_build_progress(execution_id: &str, progress_callback: impl Fn(BuildProgress)) -> Result<(), BuildError>`
    - Real-time progress monitoring loop, polls process metrics periodically
  - `complete_build_execution(execution_id: &str, exit_code: i32, output: &str) -> Result<(), BuildError>`
    - Finalizes execution record, calculates duration, saves to disk
  - `get_session_build_history(session_id: &str, limit: usize) -> Result<BuildHistory, BuildError>`
    - High-level API for retrieving session-specific build records
  - `get_build_analytics_summary(session_ids: &[String]) -> Result<BuildAnalytics, BuildError>`
    - Aggregates analytics across multiple sessions

- `src/build/errors.rs` (new)
  - Define `BuildError` enum with variants:
    - `IoError(#[from] std::io::Error)`
    - `SerializationError(#[from] serde_json::Error)`
    - `ExecutionNotFound { id: String }`
    - `InvalidBuildType { reason: String }`
    - `MonitoringFailed { reason: String }`
    - `HistoryQueryFailed { reason: String }`

- `src/build/mod.rs` (new)
  - Public module exports: types, operations, handler, errors
  - Re-export primary types: BuildExecution, BuildMetrics, BuildHistory, BuildStatus, BuildType

**Progress Display Module (`src/build/progress.rs`):**

- `src/build/progress.rs` (new)
  - `create_progress_bar(total_steps: u64, message: &str) -> ProgressBar`
    - Creates indicatif progress bar with custom styling
  - `update_progress(progress_bar: &ProgressBar, step: usize, message: &str)`
    - Updates progress display with current step and status
  - `finish_progress(progress_bar: &ProgressBar, status: BuildStatus)`
    - Completes progress bar with final status (success/failure icon)
  - `create_multi_progress() -> MultiProgress`
    - For managing multiple concurrent build progress indicators

**Tests:**

- `tests/build/test_types.rs` (new)
  - Test serialization/deserialization of all build types
  - Test backward compatibility with optional fields
  - Test BuildStatus and BuildType enum variants

- `tests/build/test_operations.rs` (new)
  - Test atomic file writes for build executions
  - Test loading build history with filtering
  - Test cleanup of old records based on retention policy
  - Test query operations with various filters

- `tests/build/test_handler.rs` (new)
  - Test build monitoring lifecycle (start → monitor → complete)
  - Test analytics calculation accuracy
  - Test error handling for invalid execution IDs
  - Test concurrent build monitoring scenarios

- `tests/integration/test_build_monitoring.rs` (new)
  - End-to-end test: create session → start build → monitor → complete → query history
  - Test integration with health monitoring
  - Test real cargo command monitoring (if feasible in test environment)

## Relevant Research & Documentation

### Rust Progress Tracking & Real-Time Monitoring

- [Indicatif - Progress Bar Library](https://docs.rs/indicatif/latest/indicatif/)
  - [ProgressBar API](https://docs.rs/indicatif/latest/indicatif/struct.ProgressBar.html) - Core progress tracking with Sync/Send support for multi-threaded contexts
  - [MultiProgress](https://docs.rs/indicatif/latest/indicatif/struct.MultiProgress.html) - Managing multiple concurrent progress bars for parallel builds
  - Supports both bounded (progress percentage) and unbounded (spinner) indicators
  - Integration with Rayon for parallel iterator progress tracking

- [Building a Real-Time System Monitor in Rust Terminal](https://thenewstack.io/building-a-real-time-system-monitor-in-rust-terminal/)
  - [Metrics Collection Patterns](https://thenewstack.io/building-a-real-time-system-monitor-in-rust-terminal/#metrics-collectors) - Independent collectors with 1-second refresh intervals
  - Color-coded progress visualization and configurable alert thresholds
  - Techniques for continuous monitoring and real-time accuracy

### Metrics & Observability

- [metrics-rs/metrics - Metrics Ecosystem](https://github.com/metrics-rs/metrics)
  - [Core Metrics Crate](https://docs.rs/metrics) - Lightweight, composable metrics collection (counters, gauges, histograms)
  - Best practices: avoid high-cardinality labels (user IDs, request IDs) for metric dimensions
  - Zero-cost abstractions for production observability

- [OpenTelemetry Rust Integration](https://www.datadoghq.com/blog/monitor-rust-otel/)
  - [Instrumentation Guide](https://oneuptime.com/blog/post/2026-01-07-rust-opentelemetry-instrumentation/view) - Vendor-neutral telemetry with traces, metrics, and logs
  - Async-native support for tokio/async-std with minimal runtime overhead
  - Graceful shutdown: always flush pending telemetry before exit

- [How to Setup Metrics in Rust](https://www.hamzak.xyz/blog-posts/how-to-setup-and-use-metrics-in-rust)
  - Practical patterns for library and application metrics
  - Combining metrics with labels to reduce redundancy and improve queryability

### Performance Benchmarking & Analytics

- [Rust Performance Book - Benchmarking](https://nnethercote.github.io/perf-book/benchmarking.html)
  - [Criterion Benchmarking](https://lib.rs/crates/criterion) - Statistical microbenchmarking with regression detection
  - [Divan](https://lib.rs/crates/divan) - Modern benchmark framework alternative
  - [Hyperfine](https://github.com/sharkdp/hyperfine) - General-purpose CLI benchmarking tool

- [Rust Performance Book - Profiling](https://nnethercote.github.io/perf-book/profiling.html)
  - Flamegraph generation, allocator behavior analysis
  - Profiling tools: perf, Valgrind, cargo-flamegraph

- [Benchmark Crate](https://crates.io/crates/benchmark)
  - Statistical microbenchmarking with comparative analysis
  - Lightweight APM for production: real-time performance metrics for database queries, API response times
  - Continuous benchmarking on CI with regression detection

### Build System Integration

- [Cargo Test Documentation](https://doc.rust-lang.org/cargo/commands/cargo-test.html)
  - [Test Organization](https://doc.rust-lang.org/cargo/guide/tests.html) - Unit tests in src/, integration tests in tests/
  - Parallel test execution with libtest harness
  - Custom test harness: set `harness = false` in Cargo.toml

- [cargo-nextest - Next-Generation Test Runner](https://nexte.st/)
  - Faster, more reliable test runs with modern execution model
  - Features: automatic retries, test partitioning, JUnit XML export, profile support
  - Integration for advanced test monitoring scenarios

- [Custom Integration Test Harness in Rust](https://tjtelan.com/blog/rust-custom-test-harness/)
  - Building custom test execution frameworks
  - Hooks for pre/post test execution monitoring

- [Cargo Build Documentation](https://doc.rust-lang.org/cargo/commands/cargo-build.html)
  - Build targets and artifact generation
  - Exit codes and error reporting patterns

### Time-Series & Historical Data

- [Datadog's Rust Time-Series Engine](https://www.datadoghq.com/blog/engineering/rust-timeseries-engine/)
  - Building performant time-series databases in Rust
  - Techniques for storing and querying historical metrics at scale

### Additional Resources

- [Rust in 2026 Trends](https://medium.com/@blogs-world/rust-in-2026-what-actually-changed-whats-trending-and-what-to-build-next-d70e38a4ad97)
  - Performance profiling as a standard operational skill
  - Focus on predictable performance, safe concurrency, memory safety
  - Increased adoption in infrastructure, backends, edge services, CLI tools

- [Composing Observable Rust Applications](https://blog.logrocket.com/composing-underpinnings-observable-rust-application/)
  - Architectural patterns for building observable systems in Rust
  - Combining tracing, metrics, and structured logging

## Implementation Plan

### Phase 1: Foundation (Core Types & Storage)

**Objective**: Establish data models, error handling, and persistence layer for build execution tracking.

**Tasks**:
1. Create `src/build/` module directory structure
2. Define core types in `src/build/types.rs`:
   - `BuildExecution`, `BuildStep`, `BuildMetrics`, `BuildStatus`, `BuildType`, `BuildHistory`, `BuildAnalytics`
   - Derive `Serialize`, `Deserialize`, `Debug`, `Clone` for all types
   - Use `#[serde(default)]` for optional fields to ensure backward compatibility
3. Implement error types in `src/build/errors.rs`:
   - `BuildError` enum with thiserror derive macro
   - Context-rich error variants for all failure modes
4. Implement file operations in `src/build/operations.rs`:
   - `save_build_execution_to_file()` - atomic JSON write pattern
   - `load_build_history()` - batch load and parse JSON files
   - `query_build_executions()` - flexible filtering and querying
   - `cleanup_old_build_records()` - retention policy enforcement
   - `calculate_build_analytics()` - statistics aggregation
5. Create `src/build/mod.rs` with public exports
6. Add `mod build;` to `src/lib.rs`
7. Update `~/.shards/` directory structure to include `builds/` subdirectory

**Testing**: Create `tests/build/test_types.rs` and `tests/build/test_operations.rs` for unit tests

### Phase 2: Core Monitoring Implementation

**Objective**: Implement real-time build monitoring, progress tracking, and lifecycle management.

**Tasks**:
1. Implement monitoring logic in `src/build/handler.rs`:
   - `start_build_monitoring()` - initialize execution tracking
   - `monitor_build_progress()` - real-time metrics collection loop
   - `complete_build_execution()` - finalize and persist execution record
   - `get_session_build_history()` - query interface for session-specific history
   - `get_build_analytics_summary()` - cross-session analytics
2. Add Cargo dependency: `indicatif = "0.17"` for progress bars
3. Implement progress display in `src/build/progress.rs`:
   - `create_progress_bar()` - styled progress bar creation
   - `update_progress()` - real-time progress updates
   - `finish_progress()` - completion with status indicators
   - `create_multi_progress()` - concurrent progress management
4. Integrate with process monitoring:
   - Use `src/process/operations.rs::get_process_metrics()` for CPU/memory tracking
   - Poll metrics periodically during build execution
   - Store resource usage in `BuildMetrics`
5. Integrate with event logging:
   - Emit structured logs in `src/core/logging.rs` format
   - Events: `build.started`, `build.step_completed`, `build.finished`, `build.failed`
   - Include correlation IDs: session_id, execution_id, timestamps

**Testing**: Create `tests/build/test_handler.rs` for handler unit tests

### Phase 3: Integration with Existing Systems

**Objective**: Extend sessions, health monitoring, and configuration to include build tracking.

**Tasks**:
1. Extend `src/sessions/types.rs::Session` struct:
   - Add `pub last_build_id: Option<String>` field with `#[serde(default)]`
   - Add `pub build_history_path: Option<PathBuf>` field with `#[serde(default)]`
2. Update `src/sessions/handler.rs`:
   - Initialize `build_history_path` when creating new sessions (set to `~/.shards/builds/<session_id>/`)
   - Update session save operations to persist build references
   - Add hooks to trigger build monitoring when cargo commands are detected
3. Extend `src/health/types.rs::HealthMetrics` struct:
   - Add `pub last_build_status: Option<BuildStatus>` field
   - Add `pub last_build_duration_ms: Option<u64>` field
4. Update `src/health/handler.rs`:
   - Query latest build execution when calculating health
   - Include build status in health determination logic (e.g., recent build failure → warning indicator)
   - Display build metrics in health output
5. Extend `src/core/config.rs` configuration schema:
   - Add `[build]` section with fields: `history_retention_days` (default: 30), `track_metrics` (default: true), `progress_indicators` (default: true), `auto_monitor_cargo` (default: true)
   - Implement hierarchical config merging for build settings
6. Update backward compatibility tests:
   - Verify old session files deserialize correctly with new optional fields
   - Test health metrics with and without build data

**Testing**: Update existing tests in `tests/sessions/` and `tests/health/` to verify integration

### Phase 4: CLI Commands & User Interface

**Objective**: Expose build monitoring functionality through CLI commands with rich output formatting.

**Tasks**:
1. Add build commands to `src/cli/app.rs`:
   - `shards build-history <session_name>` - display build history for a session
   - `shards build-status <session_name>` - show current/latest build status
   - `shards build-analytics [session_name]` - analyze build performance (single session or all)
2. Implement command handlers in `src/cli/commands.rs`:
   - `handle_build_history()` - query and display execution records
   - `handle_build_status()` - show real-time or latest build status
   - `handle_build_analytics()` - calculate and display analytics
3. Add table formatting in `src/cli/table.rs`:
   - `format_build_history_table()` - tabular display of execution records (timestamp, type, status, duration, exit code)
   - `format_build_analytics_table()` - analytics summary (avg duration, success rate, failure patterns)
   - `format_build_metrics_table()` - detailed metrics view (CPU, memory, I/O)
4. Enhance existing commands:
   - Update `shards info <session_name>` to include last build status
   - Update `shards health` to display build status alongside process health
   - Update `shards list` to optionally show last build status column

**Testing**: Add CLI integration tests (manual testing or using `assert_cmd` crate if feasible)

### Phase 5: Advanced Features & Polish

**Objective**: Add real-time monitoring hooks, retention cleanup, and advanced analytics.

**Tasks**:
1. Implement automatic build detection:
   - Monitor session processes for cargo command execution patterns
   - Automatically start build tracking when cargo test/build/check detected
   - Use process command-line argument inspection from `sysinfo`
2. Add retention policy enforcement:
   - Create background cleanup task or CLI command: `shards cleanup-builds`
   - Remove build records older than configured `history_retention_days`
   - Log cleanup operations to event stream
3. Implement advanced analytics:
   - Build duration trends over time (detect performance regressions)
   - Failure pattern analysis (most common failure types, error messages)
   - Resource usage trends (memory growth, CPU spikes)
4. Add export functionality:
   - `shards build-export <session_name> --format json|csv` - export build history
   - JSON format for programmatic analysis
   - CSV format for spreadsheet import
5. Add documentation:
   - Update README.md with build monitoring examples
   - Add usage guide to `docs/BUILD_MONITORING.md`
   - Document configuration options in `docs/CONFIGURATION.md`

**Testing**: Create `tests/integration/test_build_monitoring.rs` for end-to-end scenarios

## Step by Step Tasks

IMPORTANT: Execute every step in order, top to bottom.

### Step 1: Create Build Module Structure

- Create directory: `src/build/`
- Create files: `src/build/types.rs`, `src/build/errors.rs`, `src/build/operations.rs`, `src/build/handler.rs`, `src/build/progress.rs`, `src/build/mod.rs`
- Add `mod build;` to `src/lib.rs` to register the new module

### Step 2: Define Core Types and Error Handling

- In `src/build/types.rs`, define all core data structures:
  - `BuildStatus` enum: Queued, Running, Success, Failed, Timeout, Cancelled (with Serialize, Deserialize, Debug, Clone, PartialEq derives)
  - `BuildType` enum: CargoTest, CargoBuild, CargoCheck, CargoClippy, Custom(String) (with Serialize, Deserialize, Debug, Clone, PartialEq derives)
  - `BuildStep` struct: name, status, start_time, end_time, duration_ms, output_summary (with Serialize, Deserialize, Debug, Clone derives)
  - `BuildMetrics` struct: cpu_usage_percent, memory_usage_mb, peak_memory_mb, io_wait_ms (all optional, with Serialize, Deserialize, Debug, Clone derives)
  - `BuildExecution` struct: id, session_id, build_type, status, command, start_time, end_time, duration_ms, exit_code, steps, metrics (with Serialize, Deserialize, Debug, Clone derives, use RFC3339 for timestamps)
  - `BuildHistory` struct: session_id, executions, total_count, success_count, failure_count, avg_duration_ms (with Serialize, Deserialize, Debug, Clone derives)
  - `BuildAnalytics` struct: total_executions, success_rate, avg_duration_ms, failure_patterns (HashMap<String, usize>), resource_trends (with Serialize, Deserialize, Debug, Clone derives)
- In `src/build/errors.rs`, define `BuildError` enum using thiserror:
  - Variants: IoError, SerializationError, ExecutionNotFound, InvalidBuildType, MonitoringFailed, HistoryQueryFailed (all with context fields)
- Add comprehensive type documentation using Google-style docstrings

### Step 3: Implement File Operations

- In `src/build/operations.rs`, implement:
  - `save_build_execution_to_file(execution: &BuildExecution, dir: &Path) -> Result<(), BuildError>`:
    - Use atomic write pattern (write to temp file, then rename)
    - Filename format: `<execution_id>.json`
    - Pretty-print JSON with `serde_json::to_string_pretty()`
    - Create parent directories if they don't exist
    - Log event: `build.execution_saved`
  - `load_build_history(session_id: &str, dir: &Path) -> Result<Vec<BuildExecution>, BuildError>`:
    - List all JSON files in `<dir>/<session_id>/` directory
    - Parse each file, skip corrupted files with warning log
    - Sort by start_time descending (most recent first)
    - Return Vec of BuildExecution records
  - `query_build_executions(dir: &Path, session_id: Option<&str>, limit: usize, status_filter: Option<BuildStatus>) -> Result<Vec<BuildExecution>, BuildError>`:
    - Flexible query with optional filtering by session and status
    - Apply limit after filtering
    - Return sorted results
  - `cleanup_old_build_records(retention_days: u64, dir: &Path) -> Result<usize, BuildError>`:
    - Calculate cutoff date: now - retention_days
    - Iterate through build records, delete files older than cutoff
    - Return count of deleted records
    - Log event: `build.cleanup_completed`
  - `calculate_build_analytics(executions: &[BuildExecution]) -> BuildAnalytics`:
    - Calculate total_executions, success_rate, avg_duration_ms
    - Aggregate failure_patterns from failed builds (extract error type from output)
    - Return BuildAnalytics struct
- Add type hints for all function parameters and return types
- Use structured logging with tracing macros (info!, warn!, error!) for all operations

### Step 4: Create Unit Tests for Types and Operations

- Create `tests/build/` directory structure
- In `tests/build/test_types.rs`:
  - Test BuildStatus and BuildType enum serialization/deserialization
  - Test BuildExecution serialization with all fields populated
  - Test BuildExecution deserialization with missing optional fields (backward compatibility)
  - Test BuildMetrics with None values for all optional fields
  - Mark all tests with `#[test]` and optionally `#[cfg(test)]`
- In `tests/build/test_operations.rs`:
  - Test `save_build_execution_to_file()` creates correct JSON file
  - Test `load_build_history()` loads and sorts records correctly
  - Test `query_build_executions()` with various filters (status, session_id, limit)
  - Test `cleanup_old_build_records()` removes only old records
  - Test `calculate_build_analytics()` computes correct statistics
  - Use temp directories for file operations (unique names with process ID)
  - Clean up temp directories after each test
- Run tests: `cargo test tests/build/test_types.rs tests/build/test_operations.rs`

### Step 5: Implement Build Monitoring Handler

- Add dependency to `Cargo.toml`: `indicatif = "0.17"`
- In `src/build/handler.rs`, implement:
  - `start_build_monitoring(session: &Session, build_type: BuildType, command: &str) -> Result<BuildExecution, BuildError>`:
    - Generate unique execution ID (UUID or timestamp-based)
    - Create BuildExecution record with status=Running, start_time=now
    - Initialize empty steps and metrics
    - Save initial execution record to disk
    - Log event: `build.started` with session_id, execution_id, build_type, command
    - Return BuildExecution
  - `monitor_build_progress(execution: &mut BuildExecution, process_pid: u32) -> Result<(), BuildError>`:
    - Poll process metrics using `src/process/operations.rs::get_process_metrics()`
    - Update BuildMetrics: cpu_usage_percent, memory_usage_mb
    - Track peak_memory_mb across polling intervals
    - Continue until process exits or timeout
    - Return Result
  - `complete_build_execution(execution: &mut BuildExecution, exit_code: i32, output_summary: Option<String>) -> Result<(), BuildError>`:
    - Set end_time=now, calculate duration_ms
    - Set status based on exit_code (0=Success, non-zero=Failed)
    - Set exit_code field
    - Add final step with output summary if provided
    - Save updated execution record to disk
    - Log event: `build.finished` with execution_id, status, duration_ms, exit_code
    - Return Result
  - `get_session_build_history(session_id: &str, limit: usize) -> Result<BuildHistory, BuildError>`:
    - Call `load_build_history()` to get executions
    - Apply limit
    - Calculate total_count, success_count, failure_count, avg_duration_ms
    - Return BuildHistory struct
  - `get_build_analytics_summary(session_ids: &[String]) -> Result<BuildAnalytics, BuildError>`:
    - Load executions for all specified sessions
    - Aggregate into single Vec<BuildExecution>
    - Call `calculate_build_analytics()`
    - Return BuildAnalytics
- Add comprehensive function docstrings with Args, Returns, Raises sections

### Step 6: Implement Progress Display

- In `src/build/progress.rs`, implement:
  - `create_progress_bar(total_steps: u64, message: &str) -> ProgressBar`:
    - Create ProgressBar with indicatif
    - Set style: `[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}`
    - Set message
    - Return ProgressBar
  - `update_progress(progress_bar: &ProgressBar, step: usize, message: &str)`:
    - Increment progress position
    - Update message
  - `finish_progress(progress_bar: &ProgressBar, status: BuildStatus)`:
    - Set final message based on status (✅ Success, ❌ Failed, etc.)
    - Call `finish_and_clear()` or `abandon()` based on status
  - `create_multi_progress() -> MultiProgress`:
    - Create MultiProgress for managing multiple concurrent progress bars
    - Return MultiProgress
- Document all functions with usage examples in docstrings

### Step 7: Create Unit Tests for Handler and Progress

- In `tests/build/test_handler.rs`:
  - Test `start_build_monitoring()` creates and saves execution record
  - Test `complete_build_execution()` updates status and calculates duration correctly
  - Test `get_session_build_history()` returns correct BuildHistory
  - Test `get_build_analytics_summary()` aggregates across sessions
  - Test error handling for invalid execution IDs
  - Use mock Session objects for testing
  - Clean up temp files after tests
- Run tests: `cargo test tests/build/test_handler.rs`

### Step 8: Extend Session Types and Integration

- In `src/sessions/types.rs`, extend `Session` struct:
  - Add field: `#[serde(default)] pub last_build_id: Option<String>`
  - Add field: `#[serde(default)] pub build_history_path: Option<PathBuf>`
  - Update docstrings to document new fields
- In `src/sessions/handler.rs`, update session creation:
  - Set `build_history_path` to `~/.shards/builds/<session_id>/` when creating new sessions
  - Create the build history directory if it doesn't exist
  - Initialize `last_build_id` to None
- Update backward compatibility test in `tests/sessions/`:
  - Verify old session JSON without build fields deserializes correctly
  - Verify new fields default to None/default values

### Step 9: Extend Health Monitoring Integration

- In `src/health/types.rs`, extend `HealthMetrics` struct:
  - Add field: `pub last_build_status: Option<BuildStatus>`
  - Add field: `pub last_build_duration_ms: Option<u64>`
  - Update docstrings
- In `src/health/handler.rs`, update health calculation:
  - Query latest build execution for the session using `get_session_build_history(session_id, 1)`
  - If build exists, populate `last_build_status` and `last_build_duration_ms` in HealthMetrics
  - Consider recent build failures in health status determination (e.g., Failed build within last 10 minutes → include in status icon/message)
- Update health output display to include build status

### Step 10: Extend Configuration Schema

- In `src/core/config.rs`, add build configuration:
  - Define `BuildConfig` struct with fields: `history_retention_days: u64`, `track_metrics: bool`, `progress_indicators: bool`, `auto_monitor_cargo: bool`
  - Add `pub build: BuildConfig` field to `ShardsConfig` struct
  - Implement `Default` for `BuildConfig` (retention=30, track_metrics=true, progress_indicators=true, auto_monitor_cargo=true)
  - Update TOML parsing to read `[build]` section
  - Update hierarchical config merging to include build settings
- Document configuration options in code comments

### Step 11: Add CLI Commands for Build Monitoring

- In `src/cli/app.rs`, define new subcommands:
  - `build-history <session_name> [--limit <n>] [--status <status>]` - Display build history for a session
  - `build-status <session_name>` - Show current/latest build status
  - `build-analytics [session_name]` - Analyze build performance (single session or all sessions)
  - `build-export <session_name> --format <json|csv>` - Export build history
- Register commands with clap using derive macros
- In `src/cli/commands.rs`, implement command handlers:
  - `handle_build_history(session_name: &str, limit: Option<usize>, status_filter: Option<BuildStatus>) -> Result<(), Box<dyn Error>>`:
    - Load session by name
    - Call `get_session_build_history()`
    - Format and display results using table formatter
  - `handle_build_status(session_name: &str) -> Result<(), Box<dyn Error>>`:
    - Load session, get latest build execution
    - Display detailed status, metrics, steps
  - `handle_build_analytics(session_name: Option<&str>) -> Result<(), Box<dyn Error>>`:
    - If session specified, get analytics for that session
    - Otherwise, aggregate across all sessions
    - Display analytics summary
  - `handle_build_export(session_name: &str, format: &str) -> Result<(), Box<dyn Error>>`:
    - Load build history
    - Serialize to JSON or CSV based on format
    - Write to stdout or file

### Step 12: Implement Table Formatting for Build Output

- In `src/cli/table.rs`, implement:
  - `format_build_history_table(history: &BuildHistory) -> String`:
    - Create table with columns: Timestamp, Type, Status, Duration, Exit Code
    - Format timestamps as relative time (e.g., "2 hours ago")
    - Format duration as human-readable (e.g., "1m 23s")
    - Use status icons (✅ ❌ ⏱️) for visual clarity
    - Return formatted string
  - `format_build_analytics_table(analytics: &BuildAnalytics) -> String`:
    - Create summary section: Total Executions, Success Rate, Avg Duration
    - Create failure patterns section: table of error types and counts
    - Return formatted string
  - `format_build_metrics_table(metrics: &BuildMetrics) -> String`:
    - Create table with rows: CPU Usage, Memory Usage, Peak Memory, I/O Wait
    - Format percentages and byte sizes appropriately
    - Return formatted string
- Use existing table formatting patterns from `src/cli/table.rs`

### Step 13: Enhance Existing CLI Commands

- Update `src/cli/commands.rs::handle_info()`:
  - After displaying session info, check for `last_build_id`
  - If present, load and display last build execution summary
  - Include: status, duration, timestamp
- Update `src/cli/commands.rs::handle_health()`:
  - Include build status in health output table
  - Add column: "Last Build" with status and duration
- Update `src/cli/commands.rs::handle_list()`:
  - Add optional `--show-builds` flag
  - If flag present, add "Last Build" column to session list

### Step 14: Create Integration Tests

- Create `tests/integration/test_build_monitoring.rs`:
  - Test end-to-end workflow:
    1. Create session
    2. Start build monitoring
    3. Simulate build execution (sleep for known duration)
    4. Complete build execution
    5. Query build history
    6. Verify analytics calculation
  - Test health monitoring integration:
    1. Create session with build history
    2. Query health, verify build status included
  - Test CLI commands (if feasible):
    1. Use `std::process::Command` to invoke CLI
    2. Verify output format and content
  - Mark tests with `#[test]` and optionally `#[cfg(test)]`
  - Use temp directories and clean up after tests

### Step 15: Implement Automatic Build Detection

- In `src/build/handler.rs` or new `src/build/detector.rs`:
  - Implement `detect_cargo_command(process_pid: u32) -> Option<BuildType>`:
    - Use `sysinfo` to get process command line arguments
    - Parse arguments to identify cargo commands: test, build, check, clippy
    - Return corresponding BuildType or None
  - Implement background monitoring task or hook in session lifecycle:
    - Periodically check active session processes for cargo commands
    - If detected and not already monitored, call `start_build_monitoring()`
    - Requires careful handling to avoid duplicate monitoring

### Step 16: Implement Retention Policy Cleanup

- Add CLI command: `shards cleanup-builds [--retention-days <n>]`
  - In `src/cli/app.rs`, register command
  - In `src/cli/commands.rs`, implement `handle_cleanup_builds(retention_days: Option<u64>)`:
    - Use configured retention days or command-line override
    - Call `cleanup_old_build_records()`
    - Display count of removed records
    - Log event: `build.cleanup_completed`
- Optionally implement automatic cleanup:
  - Add background task in session lifecycle to periodically run cleanup
  - Configurable via `[build] auto_cleanup = true` in config

### Step 17: Implement Advanced Analytics Features

- In `src/build/operations.rs`, add:
  - `calculate_duration_trend(executions: &[BuildExecution]) -> Vec<(String, u64)>`:
    - Group executions by time bucket (daily or weekly)
    - Calculate average duration per bucket
    - Return time-series data for visualization
  - `identify_failure_patterns(executions: &[BuildExecution]) -> HashMap<String, usize>`:
    - Extract error messages/types from failed builds
    - Count occurrences of each error pattern
    - Return sorted map by frequency
  - `calculate_resource_trends(executions: &[BuildExecution]) -> ResourceTrends`:
    - Analyze CPU and memory usage over time
    - Identify spikes or growth patterns
    - Return structured data for analysis
- Update `BuildAnalytics` struct to include new fields: duration_trend, resource_trends

### Step 18: Add Export Functionality

- In `src/build/handler.rs` or new `src/build/export.rs`:
  - Implement `export_build_history_json(history: &BuildHistory) -> Result<String, BuildError>`:
    - Serialize BuildHistory to pretty-printed JSON
    - Return JSON string
  - Implement `export_build_history_csv(history: &BuildHistory) -> Result<String, BuildError>`:
    - Convert BuildHistory to CSV format
    - Columns: Timestamp, Session, Type, Status, Duration, Exit Code, CPU, Memory
    - Return CSV string
- Wire up to CLI command `handle_build_export()`

### Step 19: Linting and Type Checking

- Run linter: `cargo clippy -- -D warnings`
  - Fix all clippy warnings and errors
  - Ensure code follows Rust best practices
- Run formatter: `cargo fmt`
  - Ensure consistent code formatting
- Run type checker: `cargo check`
  - Verify all type annotations are correct
  - Fix any compilation errors

### Step 20: Run Full Test Suite

- Run all unit tests: `cargo test --lib`
  - Verify all unit tests pass
  - Fix any failing tests
- Run all integration tests: `cargo test --test '*'`
  - Verify integration tests pass
  - Fix any failing tests
- Run tests with coverage (if available): `cargo tarpaulin` or `cargo llvm-cov`
  - Aim for >80% code coverage for new build module

### Step 21: Documentation and User Guide

- Create `docs/BUILD_MONITORING.md`:
  - Overview of build monitoring system
  - Usage examples for all CLI commands
  - Configuration options explanation
  - Troubleshooting guide
- Update `README.md`:
  - Add "Build Monitoring" section to features list
  - Include quick start examples
  - Link to detailed documentation
- Update `docs/CONFIGURATION.md` (if exists):
  - Document `[build]` configuration section
  - Provide example configurations for common use cases
- Add inline code documentation:
  - Ensure all public functions have comprehensive docstrings
  - Add module-level documentation to `src/build/mod.rs`

### Step 22: Manual Testing and Validation

- Start development server or build CLI: `cargo build --release`
- Test build monitoring manually:
  1. Create a shard: `shards create test-build --agent claude`
  2. Run a build in the shard (e.g., `cargo test` in worktree)
  3. Monitor build execution (if automatic detection works) or manually start monitoring
  4. Query build history: `shards build-history test-build`
  5. Check health with build status: `shards health test-build`
  6. Analyze build performance: `shards build-analytics test-build`
  7. Export build history: `shards build-export test-build --format json`
- Test configuration options:
  - Modify `~/.shards/config.toml` to change retention days
  - Test cleanup command: `shards cleanup-builds`
- Test edge cases:
  - Build failures (exit code non-zero)
  - Long-running builds
  - Multiple concurrent builds
  - Session without builds
- Verify structured logs:
  - Check that build events are logged correctly with correlation IDs
  - Verify log format matches existing patterns

### Step 23: Validation Commands

Execute every command to validate the feature works correctly with zero regressions.

**Linting and Type Checking:**
- `cargo clippy -- -D warnings` - Lint check must pass with zero warnings
- `cargo fmt --check` - Format check must pass
- `cargo check` - Type check must pass

**Testing:**
- `cargo test --lib` - All unit tests must pass
- `cargo test --test '*'` - All integration tests must pass
- `cargo test` - Full test suite must pass with zero failures

**Build Validation:**
- `cargo build --release` - Release build must succeed
- `./target/release/shards --version` - Verify CLI runs
- `./target/release/shards --help` - Verify help output includes new commands

**Manual Feature Validation:**
- Create test shard: `shards create test-monitoring --agent claude`
- Run build in shard worktree: `cd .shards/<hash>/test-monitoring && cargo test`
- Query build history: `shards build-history test-monitoring`
- Check build status: `shards build-status test-monitoring`
- View analytics: `shards build-analytics`
- Export history: `shards build-export test-monitoring --format json > build-history.json`
- Verify health integration: `shards health test-monitoring`
- Test cleanup: `shards cleanup-builds --retention-days 0` (should remove all builds)
- Verify structured logs show proper correlation IDs and build events
- Destroy test shard: `shards destroy test-monitoring`

**Regression Testing:**
- Verify all existing commands still work: `shards list`, `shards info <name>`, `shards health`
- Verify backward compatibility: load old session files without build fields
- Run existing test suite: `cargo test` (should have zero regressions)

## Testing Strategy

See `TESTING.md` for complete testing requirements. All test files follow the module structure.

### Unit Tests

All unit tests marked with `#[test]` attribute and organized in module-adjacent `tests/build/` directory.

**Core Types Testing (`tests/build/test_types.rs`):**
- Test serialization/deserialization of BuildStatus enum (all variants: Queued, Running, Success, Failed, Timeout, Cancelled)
- Test serialization/deserialization of BuildType enum (CargoTest, CargoBuild, CargoCheck, CargoClippy, Custom)
- Test BuildExecution struct serialization with all fields populated
- Test BuildExecution deserialization with missing optional fields (backward compatibility verification)
- Test BuildStep struct with various timestamps and durations
- Test BuildMetrics struct with None values for all optional fields
- Test BuildHistory struct calculation of counts and averages
- Test BuildAnalytics struct aggregation logic

**File Operations Testing (`tests/build/test_operations.rs`):**
- Test `save_build_execution_to_file()` creates correct JSON file with proper formatting
- Test atomic write pattern (verify temp file → rename behavior)
- Test `load_build_history()` loads all JSON files and sorts by timestamp descending
- Test `load_build_history()` handles corrupted JSON files gracefully (skips with warning)
- Test `query_build_executions()` with no filters returns all executions
- Test `query_build_executions()` with session_id filter returns only matching executions
- Test `query_build_executions()` with status_filter returns only matching statuses
- Test `query_build_executions()` with limit applies correctly
- Test `cleanup_old_build_records()` removes only records older than retention threshold
- Test `cleanup_old_build_records()` preserves recent records
- Test `cleanup_old_build_records()` returns correct count of deleted records
- Test `calculate_build_analytics()` computes correct total_executions
- Test `calculate_build_analytics()` computes correct success_rate
- Test `calculate_build_analytics()` computes correct avg_duration_ms
- Test `calculate_build_analytics()` identifies failure patterns correctly

**Handler Testing (`tests/build/test_handler.rs`):**
- Test `start_build_monitoring()` creates BuildExecution with correct initial state
- Test `start_build_monitoring()` saves execution record to disk
- Test `start_build_monitoring()` generates unique execution IDs
- Test `complete_build_execution()` updates status to Success for exit_code=0
- Test `complete_build_execution()` updates status to Failed for exit_code!=0
- Test `complete_build_execution()` calculates duration_ms correctly
- Test `complete_build_execution()` saves updated execution record to disk
- Test `get_session_build_history()` returns correct BuildHistory with limit applied
- Test `get_session_build_history()` calculates success_count and failure_count correctly
- Test `get_build_analytics_summary()` aggregates across multiple sessions
- Test error handling for ExecutionNotFound when loading non-existent execution
- Test concurrent build monitoring scenarios (multiple executions for same session)

**Progress Display Testing (`tests/build/test_progress.rs`):**
- Test `create_progress_bar()` returns configured ProgressBar
- Test `update_progress()` advances progress correctly
- Test `finish_progress()` completes with correct status message
- Test `create_multi_progress()` returns MultiProgress instance

**Session Integration Testing (`tests/sessions/test_build_integration.rs`):**
- Test Session deserialization with build fields present
- Test Session deserialization without build fields (backward compatibility)
- Test build_history_path initialization when creating new sessions

**Health Integration Testing (`tests/health/test_build_integration.rs`):**
- Test HealthMetrics includes build status when available
- Test HealthMetrics with None build status when no builds exist
- Test health calculation considers recent build failures

### Integration Tests

Integration tests marked with `#[test]` attribute and placed in `tests/integration/test_build_monitoring.rs`.

**End-to-End Build Monitoring:**
- Test complete workflow: create session → start monitoring → simulate build → complete monitoring → query history
- Verify BuildExecution record persists correctly to disk
- Verify BuildHistory aggregates multiple executions correctly
- Verify BuildAnalytics computes statistics across full dataset

**Health Monitoring Integration:**
- Create session, run successful build, verify health includes success status
- Create session, run failed build, verify health includes failure status
- Verify health status icon/message reflects recent build outcomes

**CLI Command Integration (if feasible):**
- Use `std::process::Command` to invoke CLI binary
- Test `shards build-history` command output format
- Test `shards build-status` command output format
- Test `shards build-analytics` command output format
- Verify table formatting is correct and readable

**Retention Policy Integration:**
- Create multiple build records with varying timestamps
- Run cleanup with specific retention_days
- Verify only old records are removed

### Edge Cases

**Data Integrity:**
- Corrupted JSON file during load → should skip file and log warning, not crash
- Missing build history directory → should create on first save
- Concurrent writes to same execution record → atomic writes prevent corruption

**Process Monitoring:**
- Build process exits immediately → monitoring completes correctly
- Build process runs longer than timeout → monitoring handles timeout gracefully
- Process PID reused during monitoring → validation prevents misidentification

**Configuration:**
- Missing `[build]` section in config → uses default values
- Invalid retention_days value → validation error with helpful message
- Hierarchical config merging → project config overrides user config correctly

**Backward Compatibility:**
- Old session files without build fields → deserialize to None/default values
- Old health metrics without build fields → display without build status
- New code reading old build records → handles missing optional fields

**Resource Constraints:**
- Large number of build records → query operations remain performant
- Long-running builds → progress monitoring doesn't block other operations
- High-frequency polling → CPU/memory usage remains reasonable

**CLI Input:**
- Invalid session name → clear error message
- Non-existent build execution ID → ExecutionNotFound error
- Invalid export format → validation error with supported formats list

## Acceptance Criteria

The Build Execution Monitoring System feature is complete when ALL of the following criteria are met:

1. **Core Functionality:**
   - [ ] Build executions are tracked with unique IDs, timestamps, status, and metadata
   - [ ] BuildExecution records persist to JSON files atomically without corruption
   - [ ] Build history can be queried by session, status, and time range
   - [ ] Build analytics aggregate statistics across executions (success rate, avg duration, failure patterns)
   - [ ] Real-time progress indicators display during build execution (using indicatif)
   - [ ] Process metrics (CPU, memory) are captured during build monitoring

2. **Integration:**
   - [ ] Session struct extended with build-related fields (backward compatible)
   - [ ] Health monitoring includes last build status and duration
   - [ ] Event logging emits structured build events with correlation IDs
   - [ ] Configuration schema supports `[build]` section with all options
   - [ ] Build history directory structure created automatically (`~/.shards/builds/<session_id>/`)

3. **CLI Commands:**
   - [ ] `shards build-history <session_name>` displays build history in table format
   - [ ] `shards build-status <session_name>` shows current/latest build status
   - [ ] `shards build-analytics [session_name]` displays performance analytics
   - [ ] `shards build-export <session_name> --format json|csv` exports history
   - [ ] `shards cleanup-builds [--retention-days <n>]` removes old records
   - [ ] `shards info` includes last build status summary
   - [ ] `shards health` includes build status in output

4. **Code Quality:**
   - [ ] All functions have type annotations (strict mypy equivalent for Rust)
   - [ ] All public functions have Google-style docstrings
   - [ ] Error handling uses thiserror with context-rich variants
   - [ ] All code passes `cargo clippy -- -D warnings` with zero warnings
   - [ ] All code formatted with `cargo fmt`
   - [ ] No compilation errors with `cargo check`

5. **Testing:**
   - [ ] Unit tests for all types (serialization, deserialization, backward compatibility)
   - [ ] Unit tests for all operations (file I/O, querying, analytics calculation)
   - [ ] Unit tests for handler functions (start, monitor, complete, query)
   - [ ] Integration tests for end-to-end workflows
   - [ ] All tests pass with `cargo test`
   - [ ] Test coverage >80% for new build module code
   - [ ] Backward compatibility tests verify old data loads correctly

6. **Documentation:**
   - [ ] `docs/BUILD_MONITORING.md` created with comprehensive usage guide
   - [ ] `README.md` updated with build monitoring feature description
   - [ ] All configuration options documented with examples
   - [ ] Inline code documentation complete for all public APIs
   - [ ] Troubleshooting guide included in documentation

7. **Performance:**
   - [ ] Build history queries complete in <100ms for typical datasets (100s of records)
   - [ ] Progress monitoring polling doesn't cause visible performance impact
   - [ ] Cleanup operations complete in <1s for typical datasets
   - [ ] File I/O operations don't block CLI responsiveness

8. **User Experience:**
   - [ ] Progress bars display clearly in terminal with status indicators
   - [ ] Table output is readable and well-formatted
   - [ ] Error messages are clear and actionable
   - [ ] Build status visible in `shards list` and `shards health` output
   - [ ] Analytics provide actionable insights (failure patterns, performance trends)

9. **Validation:**
   - [ ] All validation commands pass (see Step 23)
   - [ ] Manual testing completes successfully for all CLI commands
   - [ ] Zero regressions in existing functionality (all existing tests pass)
   - [ ] Structured logs verified to include proper build events and correlation IDs

10. **Regression Prevention:**
    - [ ] All existing CLI commands work without changes
    - [ ] Old session files deserialize correctly
    - [ ] Health monitoring still works for sessions without builds
    - [ ] No performance degradation in existing operations

## Validation Commands

Execute every command to validate the feature works correctly with zero regressions.

### Linting and Type Checking

```bash
# Lint check must pass with zero warnings
cargo clippy -- -D warnings

# Format check must pass
cargo fmt --check

# Type check must pass
cargo check
```

### Testing

```bash
# Unit tests (test individual components)
cargo test --lib

# Integration tests (test full application stack)
cargo test --test '*'

# Full test suite (all tests must pass)
cargo test

# Optional: Test coverage (if tarpaulin installed)
cargo tarpaulin --out Html --output-dir ./coverage/
```

### Build Validation

```bash
# Release build must succeed
cargo build --release

# Verify CLI runs
./target/release/shards --version

# Verify help output includes new commands
./target/release/shards --help

# Check for build-related commands
./target/release/shards help | grep build
```

### Manual Feature Validation

```bash
# Create test shard
shards create test-monitoring --agent claude

# Navigate to shard worktree and run build
cd .shards/<hash>/test-monitoring
cargo test

# Back to main directory
cd ../../..

# Query build history
shards build-history test-monitoring

# Check latest build status
shards build-status test-monitoring

# View build analytics (single session)
shards build-analytics test-monitoring

# View build analytics (all sessions)
shards build-analytics

# Export build history as JSON
shards build-export test-monitoring --format json > build-history.json
cat build-history.json

# Export build history as CSV
shards build-export test-monitoring --format csv > build-history.csv
cat build-history.csv

# Verify build status in health output
shards health test-monitoring

# Verify build status in session info
shards info test-monitoring

# Verify build status in session list (if --show-builds flag implemented)
shards list --show-builds

# Test cleanup with aggressive retention (remove all)
shards cleanup-builds --retention-days 0

# Verify builds removed
shards build-history test-monitoring  # Should show "No build history found"

# Destroy test shard
shards destroy test-monitoring

# Verify cleanup
shards list  # Should not show test-monitoring
```

### Structured Logging Validation

```bash
# Set log level to see all events
export RUST_LOG=info

# Run a build and check for structured log events
# Expected events: build.started, build.step_completed, build.finished
shards create test-logging --agent claude
cd .shards/<hash>/test-logging
cargo test 2>&1 | grep -E "build\.(started|step_completed|finished)"

# Verify correlation IDs present
# Expected fields: session_id, execution_id, timestamp
```

### Regression Testing

```bash
# Verify all existing commands still work
shards list
shards health
shards info <existing_session>

# Verify backward compatibility with old session files
# (Manual test: rename old session JSON without build fields, verify loads correctly)

# Run full existing test suite (should have zero regressions)
cargo test

# Verify no performance degradation
# (Manual test: compare operation times before/after feature)
```

### Required Validation Commands

**All of the following MUST pass:**

```bash
cargo clippy -- -D warnings    # Lint check must pass
cargo fmt --check              # Format check must pass
cargo check                    # Type check must pass
cargo test                     # All tests must pass with zero regressions
cargo build --release          # Release build must succeed
```

**Manual validation checklist:**
- [ ] Create shard and run build successfully
- [ ] Query build history displays correct data
- [ ] Build status shows accurate metrics
- [ ] Analytics calculate correctly
- [ ] Export to JSON and CSV works
- [ ] Health monitoring includes build status
- [ ] Cleanup removes old records
- [ ] Structured logs include build events with correlation IDs
- [ ] All existing commands work without regressions

## Notes

### Implementation Considerations

**Performance Optimization:**
- Build history queries can become slow with thousands of records. Consider implementing indexing or pagination if performance issues arise.
- Process metrics polling should use reasonable intervals (1-2 seconds) to balance accuracy and overhead.
- Use `LazyLock` pattern for expensive initialization (similar to existing sysinfo usage in `src/process/operations.rs`).

**Future Enhancements:**
- WebSocket streaming for real-time build status updates to external dashboards
- Integration with CI/CD systems (GitHub Actions, GitLab CI) for unified monitoring
- Build notification system (desktop notifications, Slack webhooks) for failures
- Advanced analytics: build duration regression detection, resource usage anomaly detection
- Build caching metrics: cache hit rate, time saved by caching
- Distributed build monitoring: track builds across multiple machines/shards

**Configuration Best Practices:**
- Use hierarchical config: defaults → user config → project config → CLI flags
- Provide sensible defaults that work for 90% of users
- Document all config options with examples in `docs/CONFIGURATION.md`

**Error Handling Best Practices:**
- Always include context in errors (session_id, execution_id, file path)
- Use `thiserror` for ergonomic error definitions
- Log errors before returning (use `error!` macro)
- Provide actionable error messages to users

**Testing Best Practices:**
- Use temp directories with unique names (include process ID) to prevent test conflicts
- Always clean up temp files/directories after tests
- Test backward compatibility explicitly (old data must deserialize)
- Mark integration tests appropriately if they require external resources
- Aim for >80% code coverage on new code

**Documentation Best Practices:**
- Write docs from user perspective (how-to, not what-is)
- Include examples for every CLI command
- Document configuration options with clear explanations
- Provide troubleshooting section for common issues
- Keep README.md concise, link to detailed docs

### Dependencies Added

**New Cargo Dependencies:**
```toml
[dependencies]
indicatif = "0.17"  # Progress bars and spinners for terminal output
```

All other dependencies already exist in project (chrono, serde, serde_json, sysinfo, tracing, thiserror).

### Libraries and Tools Referenced

- **indicatif**: [https://docs.rs/indicatif](https://docs.rs/indicatif) - Progress bars
- **metrics-rs**: [https://github.com/metrics-rs/metrics](https://github.com/metrics-rs/metrics) - Metrics collection patterns
- **sysinfo**: [https://docs.rs/sysinfo](https://docs.rs/sysinfo) - System/process monitoring
- **chrono**: [https://docs.rs/chrono](https://docs.rs/chrono) - Timestamp handling
- **serde**: [https://docs.rs/serde](https://docs.rs/serde) - Serialization
- **thiserror**: [https://docs.rs/thiserror](https://docs.rs/thiserror) - Error handling

### Project Conventions to Follow

**Based on codebase exploration:**
- Module structure: `types.rs`, `operations.rs`, `handler.rs`, `errors.rs`, `mod.rs`
- Use RFC3339 timestamps for all temporal data: `chrono::Utc::now().to_rfc3339()`
- Atomic file writes: write to temp file, then rename (prevents corruption)
- Error handling: `thiserror` with `#[from]` for automatic conversions
- Event logging: structured logs with `tracing` macros (info!, warn!, error!)
- Configuration: hierarchical TOML with `#[serde(default)]` for backward compatibility
- Testing: temp directories named `format!("shards_test_{}", std::process::id())`
- Documentation: comprehensive docstrings for all public APIs

### Backward Compatibility Strategy

**Critical for production use:**
- All new Session fields use `#[serde(default)]` attribute
- Old session files without build fields deserialize to None/defaults
- New build monitoring module is additive (doesn't modify existing behavior)
- Health monitoring gracefully handles missing build data
- Configuration defaults ensure feature works without user intervention
- Tests explicitly verify old data formats deserialize correctly

### Security Considerations

**Safe file operations:**
- Never follow symlinks when cleaning up build directories (prevent directory traversal)
- Validate all file paths before operations (prevent path injection)
- Use atomic writes to prevent corruption from interrupted operations
- Limit file sizes when storing output summaries (prevent disk exhaustion)
- Validate retention_days parameter to prevent accidental deletion of all data

### Migration Path

**For existing Shards installations:**
1. New fields in Session are optional and default to None
2. Build history directory created on first use
3. No migration script needed (backward compatible by design)
4. Users can start using build monitoring immediately after upgrade
5. Existing sessions gain build tracking on next operation
