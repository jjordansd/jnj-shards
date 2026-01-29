# Feature: Build Execution Monitoring System

## Feature Description

A comprehensive build task execution monitoring system that provides real-time visibility into build processes running within Shards sessions. The system tracks build progress through multiple stages (initialization, compilation, testing, packaging), detects failures with detailed error context, logs execution metrics (CPU, memory, duration), and maintains a historical database of build executions. It integrates seamlessly with the existing Shards architecture to provide developers with production-grade observability into their AI agent-driven build workflows.

This feature transforms Shards from a session manager into a complete development monitoring platform by adding:
- Real-time build stage tracking with progress indicators
- Performance analytics (build duration trends, resource usage patterns)
- Failure detection with automatic log capture and categorization
- Historical execution database for trend analysis
- Build health integration with the existing health monitoring system
- Structured event logging for audit trails and debugging

## User Story

As a **developer managing multiple AI agent sessions**
I want to **monitor build execution progress, performance, and failures in real-time**
So that **I can quickly identify performance bottlenecks, diagnose build failures, and track development velocity across parallel AI workflows**

## Problem Statement

Currently, Shards provides excellent session and process monitoring but lacks visibility into what's happening inside those sessions when builds are executed. Developers face several challenges:

1. **No Build Visibility**: When an AI agent executes a build command (cargo build, npm build, etc.), there's no way to track which stage it's in (compiling, testing, packaging) or how long each stage takes.

2. **Failure Opacity**: Build failures only surface as process exit codes without context about what failed (compilation error, test failure, timeout), where it failed (specific crate/package), or why it failed (error categorization).

3. **No Performance Insights**: Developers can't answer questions like "Why is this build slower than usual?" or "Which stage is consuming the most resources?" without manually parsing logs.

4. **Missing Historical Context**: There's no database of past builds to identify trends, compare performance, or track improvements/regressions over time.

5. **Reactive vs Proactive**: Current monitoring is reactive (check status after completion) rather than proactive (real-time progress updates, predictive failure detection).

6. **Limited Health Integration**: The health system shows process-level status but doesn't understand build-specific states (Compiling, TestFailed, BuildSucceeded).

## Solution Statement

Implement a **layered build execution monitoring system** that extends the existing Shards architecture with build-specific telemetry and analytics:

**Layer 1: Build Execution Tracking**
- Create a `builds` module following the established pattern (types.rs, handler.rs, operations.rs, errors.rs)
- Define `BuildExecution` type with stages, timing, resource usage, and outcomes
- Implement build stage detection by parsing stdout/stderr streams for framework-specific patterns (cargo, npm, pytest, etc.)
- Track real-time progress by monitoring stage transitions and updating session metadata

**Layer 2: Metrics Collection**
- Extend process monitoring to sample CPU/memory at regular intervals during builds (not just on-demand)
- Store time-series metrics in a lightweight embedded database (e.g., `sled` for key-value storage)
- Calculate derived metrics: build duration, stage durations, peak resource usage, resource efficiency

**Layer 3: Failure Detection & Categorization**
- Parse build output to detect failure types: CompilationError, TestFailure, Timeout, ResourceExhaustion, DependencyError
- Extract error context: file paths, line numbers, error messages, failed test names
- Capture relevant log snippets (last N lines before failure) for quick diagnosis

**Layer 4: Historical Analysis**
- Persist `BuildExecution` records to a JSON-based database in `~/.shards/builds/`
- Index by session_id, timestamp, and build outcome for efficient queries
- Provide query operations: recent builds, builds by session, failed builds, performance trends

**Layer 5: Health Integration**
- Extend `HealthStatus` enum with build-specific states: Compiling, Testing, BuildFailed, BuildSucceeded
- Update health calculation logic to consider build stage and recent build outcomes
- Display build progress in health output (e.g., "Compiling (45% complete)")

**Layer 6: Event Stream**
- Extend structured logging with build events: `build.started`, `build.stage_transition`, `build.metrics_sampled`, `build.completed`, `build.failed`
- Ensure all events include correlation IDs (session_id, build_id) for traceability
- Follow existing logging patterns for consistency with the rest of Shards

**Architecture Decision**: Use an **observer pattern** where the build monitor attaches to running processes and streams their output through a parser, rather than requiring processes to report their own status. This preserves the existing non-invasive monitoring approach.

## Relevant Files

### Existing Files to Extend

**Core Infrastructure** (src/core/)
- `src/core/logging.rs:1-50` - Add build-specific event definitions following existing patterns (`build.started`, `build.stage_transition`, `build.completed`)
- `src/core/config.rs:1-150` - Add build monitoring configuration (sampling interval, log retention, stage detection patterns)
- `src/core/errors.rs:1-30` - Add `BuildError` trait implementation for build-specific errors

**Session Management** (src/sessions/)
- `src/sessions/types.rs:1-100` - Extend `Session` struct with optional build tracking fields (`current_build_id`, `last_build_status`, `build_count`)
- `src/sessions/handler.rs:50-200` - Integrate build monitoring into session lifecycle (start monitoring on session create, stop on destroy)
- `src/sessions/operations.rs:1-300` - Add operations for querying sessions with active builds

**Process Monitoring** (src/process/)
- `src/process/types.rs:1-80` - Add `ProcessOutput` type for capturing stdout/stderr streams
- `src/process/operations.rs:50-200` - Add streaming output capture operations (non-blocking read from process pipes)
- `src/process/operations.rs:220-250` - Extend metrics collection to support periodic sampling (currently on-demand only)

**Health Monitoring** (src/health/)
- `src/health/types.rs:10-40` - Extend `HealthStatus` enum with `Compiling`, `Testing`, `BuildFailed`, `BuildSucceeded` variants
- `src/health/types.rs:60-100` - Add build-specific fields to `HealthMetrics` (`current_build_stage`, `build_progress_percent`, `last_build_outcome`)
- `src/health/operations.rs:30-80` - Update status calculation logic to consider build state and recent build history
- `src/health/handler.rs:50-120` - Integrate build execution status into health enrichment

**CLI Interface** (src/cli/)
- `src/cli/commands.rs:1-400` - Add new CLI commands: `builds list`, `builds show <build-id>`, `builds logs <build-id>`, `builds stats <session-id>`
- `src/cli/table.rs:1-150` - Add table formatting for build listings (build ID, session, duration, status, timestamp)
- `src/cli/app.rs:20-100` - Register new `builds` subcommand with clap

### New Files to Create

**Build Monitoring Module** (src/builds/)
- `src/builds/types.rs` - Core build types:
  - `BuildId` (newtype wrapper for UUID)
  - `BuildStage` enum (Initializing, ResolvingDependencies, Compiling, Testing, Packaging, Completed, Failed)
  - `BuildStatus` enum (Running, Succeeded, Failed, Timeout, Cancelled)
  - `BuildExecution` struct (id, session_id, command, started_at, completed_at, duration_ms, stages, metrics, outcome, error_context)
  - `BuildStageTransition` struct (stage, entered_at, duration_ms, resource_usage)
  - `BuildMetrics` struct (cpu_samples, memory_samples, peak_cpu, peak_memory, average_cpu, average_memory)
  - `BuildOutcome` enum (Success, CompilationError, TestFailure, Timeout, ResourceExhaustion, DependencyError, UnknownFailure)
  - `BuildErrorContext` struct (error_type, file_path, line_number, error_message, log_snippet)

- `src/builds/handler.rs` - High-level build operations:
  - `start_build_monitoring(session_id: &str, command: &str) -> Result<BuildId, BuildError>`
  - `stop_build_monitoring(build_id: BuildId) -> Result<BuildExecution, BuildError>`
  - `get_build_status(build_id: BuildId) -> Result<BuildExecution, BuildError>`
  - `list_builds(session_id: Option<&str>, limit: usize) -> Result<Vec<BuildExecution>, BuildError>`
  - `get_build_metrics(build_id: BuildId) -> Result<BuildMetrics, BuildError>`
  - `query_builds(filters: BuildQueryFilters) -> Result<Vec<BuildExecution>, BuildError>`

- `src/builds/operations.rs` - Low-level build operations:
  - `detect_build_stage(output_line: &str, framework: BuildFramework) -> Option<BuildStage>`
  - `parse_error_context(output: &str, framework: BuildFramework) -> Option<BuildErrorContext>`
  - `sample_metrics(pid: Pid) -> Result<MetricsSample, ProcessError>`
  - `calculate_stage_duration(started_at: DateTime, completed_at: DateTime) -> u64`
  - `persist_build_execution(build: &BuildExecution, db_path: &Path) -> Result<(), IoError>`
  - `load_build_execution(build_id: BuildId, db_path: &Path) -> Result<BuildExecution, IoError>`
  - `query_builds_by_session(session_id: &str, db_path: &Path) -> Result<Vec<BuildExecution>, IoError>`
  - `cleanup_old_builds(retention_days: u32, db_path: &Path) -> Result<usize, IoError>`

- `src/builds/errors.rs` - Build-specific errors:
  - `BuildError` enum (BuildNotFound, InvalidBuildId, MonitoringFailed, MetricsUnavailable, DatabaseError, ProcessNotFound, OutputParsingFailed)
  - Implement `ShardsError` trait for `BuildError`

- `src/builds/monitor.rs` - Build monitoring worker:
  - `BuildMonitor` struct (background thread that reads process output and updates build state)
  - `start_monitoring(build_id: BuildId, pid: Pid, framework: BuildFramework) -> JoinHandle<Result<(), BuildError>>`
  - `stop_monitoring(handle: JoinHandle) -> Result<(), BuildError>`
  - Background loop: read process output → detect stage transitions → sample metrics → update build record → emit events

- `src/builds/parser.rs` - Output parsing logic:
  - `BuildFramework` enum (Cargo, Npm, PyTest, Maven, Gradle, Make, Generic)
  - `detect_framework(command: &str) -> BuildFramework`
  - `CargoParser`, `NpmParser`, `PyTestParser` - Framework-specific parsers implementing common trait
  - `ParseResult` enum (StageTransition, ErrorDetected, ProgressUpdate, NoMatch)

- `src/builds/storage.rs` - Build database operations:
  - `BuildDatabase` struct (wrapper around file-based JSON storage)
  - `init_database(db_path: &Path) -> Result<BuildDatabase, IoError>`
  - `insert_build(db: &BuildDatabase, build: &BuildExecution) -> Result<(), IoError>`
  - `update_build(db: &BuildDatabase, build: &BuildExecution) -> Result<(), IoError>`
  - `get_build(db: &BuildDatabase, build_id: BuildId) -> Result<Option<BuildExecution>, IoError>`
  - `query_builds(db: &BuildDatabase, filters: &BuildQueryFilters) -> Result<Vec<BuildExecution>, IoError>`
  - Indexing strategy: `builds/<session_id>/<build_id>.json` for efficient session-based queries

- `src/builds/mod.rs` - Module exports and public API

**Test Files** (tests/builds/)
- `tests/builds/test_types.rs` - Unit tests for build types (serialization, validation, enum conversions)
- `tests/builds/test_handler.rs` - Unit tests for handler functions (mocking process/storage dependencies)
- `tests/builds/test_operations.rs` - Unit tests for operations (stage detection, error parsing, metric calculations)
- `tests/builds/test_parser.rs` - Unit tests for framework parsers (cargo output → stage, npm errors → error context)
- `tests/builds/test_monitor.rs` - Unit tests for monitoring worker (output stream processing, state updates)
- `tests/builds/test_storage.rs` - Unit tests for database operations (CRUD, queries, indexing)
- `tests/integration/test_build_monitoring.rs` - Integration test: start session → run build → verify metrics → check database

## Relevant Research & Documentation

Use these documentation sources to guide implementation:

### Rust Ecosystem & Async Monitoring

- [tokio-metrics crate documentation](https://docs.rs/tokio-metrics/latest/tokio_metrics/)
  - [TaskMonitor](https://docs.rs/tokio-metrics/latest/tokio_metrics/struct.TaskMonitor.html) - Track async task execution metrics
  - [RuntimeMetrics](https://docs.rs/tokio/latest/tokio/runtime/struct.RuntimeMetrics.html) - Runtime-level metrics for Tokio applications
  - Key insight: Use instrumentation patterns for tracking task lifecycle and resource usage

- [Announcing Tokio Metrics 0.1](https://tokio.rs/blog/2022-02-announcing-tokio-metrics)
  - Production-grade metrics collection patterns
  - Integration with Prometheus exporters
  - Best practices for metrics aggregation

- [Getting started with Tracing | Tokio](https://tokio.rs/tokio/topics/tracing)
  - Structured logging with tracing spans
  - Event correlation and contextual logging
  - Integration with existing tracing-subscriber setup

### CI/CD Monitoring Best Practices

- [Best practices for CI/CD monitoring | Datadog](https://www.datadoghq.com/blog/best-practices-for-ci-cd-monitoring/)
  - Key metrics: build duration, failure rate, stage-level timing
  - Alerting patterns for build failures and performance degradation
  - Dashboard design for build observability

- [The Complete Guide to CI/CD Pipeline Monitoring | Splunk](https://www.splunk.com/en_us/blog/learn/monitoring-ci-cd.html)
  - Build stage tracking patterns
  - Real-time alerts and notifications
  - Metrics to track: MTTR, deployment frequency, lead time

- [Mastering CI/CD Monitoring: Essential Tools and Best Practices | Edge Delta](https://edgedelta.com/company/blog/mastering-ci-cd-monitoring)
  - Pipeline visibility and flame graphs
  - Span-based execution tracking
  - Root cause analysis for build failures

### Build System Progress Tracking

- [Ultimate guide to effective project progress tracking in 2026](https://www.hellobonsai.com/blog/project-progress-tracker)
  - Real-time progress indicators
  - Automated status updates
  - AI-powered progress prediction (future enhancement opportunity)

- [A Game Plan for Real-time Construction Progress Tracking | Autodesk](https://www.autodesk.com/blogs/construction/construction-progress-tracking/)
  - Real-time visibility patterns
  - Progress tracking methodology
  - Research insight: real-time tracking reduces schedule overruns by 20%

### Related Rust Crates

- [sysinfo crate](https://docs.rs/sysinfo/latest/sysinfo/) (already in use)
  - Process monitoring and resource usage tracking
  - Cross-platform system information

- [tracing crate](https://docs.rs/tracing/latest/tracing/) (already in use)
  - Structured, context-aware logging
  - Event correlation with spans

- [sled crate](https://docs.rs/sled/latest/sled/) (candidate for build database)
  - Embedded key-value database
  - ACID transactions, concurrent access
  - Alternative: stick with JSON files for simplicity (recommended for MVP)

- [uuid crate](https://docs.rs/uuid/latest/uuid/)
  - Generate unique build IDs
  - v4 (random) or v7 (timestamp-ordered) UUIDs

## Implementation Plan

### Phase 1: Foundation (Core Types & Configuration)

**Objective**: Establish the data model, module structure, and configuration for build monitoring without implementing the monitoring logic itself.

**Activities**:
1. Create `src/builds/` module directory and `mod.rs` with public exports
2. Define core types in `src/builds/types.rs`: `BuildId`, `BuildStage`, `BuildStatus`, `BuildExecution`, `BuildMetrics`, `BuildOutcome`, `BuildErrorContext`
3. Implement `BuildError` enum in `src/builds/errors.rs` with `ShardsError` trait
4. Add build monitoring configuration to `src/core/config.rs`: sampling interval (default 500ms), log retention (default 30 days), enabled frameworks
5. Extend `Session` type in `src/sessions/types.rs` with optional build tracking fields
6. Add `uuid` dependency to `Cargo.toml` for build ID generation

**Validation**:
- Types compile and serialize/deserialize correctly
- Configuration loads from user/project config files
- Error types implement Display and Error traits properly

### Phase 2: Core Implementation (Storage & Monitoring)

**Objective**: Implement the build database, output parsing, and monitoring worker.

**Activities**:
1. Implement storage operations in `src/builds/storage.rs`: JSON file-based database with session indexing
2. Create build database initialization in handler: create `~/.shards/builds/` directory structure
3. Implement output parsing framework in `src/builds/parser.rs`: `BuildFramework` detection, `CargoParser`, `NpmParser` implementations
4. Implement stage detection in `src/builds/operations.rs`: regex patterns for Cargo/npm output → `BuildStage` mapping
5. Implement error context extraction in `src/builds/operations.rs`: parse error messages, file paths, line numbers from build output
6. Create `BuildMonitor` worker in `src/builds/monitor.rs`: background thread that reads process stdout/stderr, detects stages, samples metrics, updates database
7. Implement handler functions in `src/builds/handler.rs`: `start_build_monitoring`, `stop_build_monitoring`, `get_build_status`, `list_builds`

**Validation**:
- Build database persists and retrieves records correctly
- Output parsers correctly identify Cargo compilation stages ("Compiling", "Running", "Finished")
- Monitor worker tracks stage transitions in real-time
- Metrics are sampled periodically during build execution

### Phase 3: Integration (Session Lifecycle & Health System)

**Objective**: Integrate build monitoring with existing session management and health monitoring systems.

**Activities**:
1. Extend session creation in `src/sessions/handler.rs`: detect if command is a build command, start monitoring if applicable
2. Extend session destruction to stop active build monitoring and persist final state
3. Extend `HealthStatus` enum in `src/health/types.rs` with build-specific states
4. Update health calculation in `src/health/operations.rs` to check for active builds and include build stage in status
5. Extend health enrichment in `src/health/handler.rs` to query current build status and include in `ShardHealth`
6. Add structured logging events throughout build lifecycle: `build.started`, `build.stage_transition`, `build.metrics_sampled`, `build.completed`, `build.failed`
7. Implement CLI commands in `src/cli/commands.rs`: `shards builds list`, `shards builds show <id>`, `shards builds stats`

**Validation**:
- Creating a session with `cargo build` automatically starts build monitoring
- `shards health` shows "Compiling (25%)" for active builds
- `shards builds list` displays recent builds with durations and statuses
- Structured logs show complete build lifecycle with correlation IDs

## Step by Step Tasks

### Step 1: Set up module structure and dependencies

- Create `src/builds/` directory
- Create `src/builds/mod.rs` with initial module exports
- Add `uuid = { version = "1.11", features = ["v4", "serde"] }` to `Cargo.toml`
- Create placeholder files: `types.rs`, `handler.rs`, `operations.rs`, `errors.rs`, `monitor.rs`, `parser.rs`, `storage.rs`
- Export builds module from `src/lib.rs`

### Step 2: Define core build types

- Implement `src/builds/types.rs`:
  - `BuildId` newtype with UUID, Display, FromStr, Serialize, Deserialize traits
  - `BuildStage` enum with all stages (Initializing, Compiling, Testing, etc.)
  - `BuildStatus` enum (Running, Succeeded, Failed, Timeout, Cancelled)
  - `BuildOutcome` enum (Success, CompilationError, TestFailure, etc.)
  - `BuildExecution` struct with all fields documented with Google-style docstrings
  - `BuildStageTransition` struct
  - `BuildMetrics` struct with CPU/memory samples
  - `BuildErrorContext` struct
  - `MetricsSample` struct (timestamp, cpu_percent, memory_bytes)
- Add proper Serde derives and RFC3339 timestamp serialization

### Step 3: Implement build error types

- Implement `src/builds/errors.rs`:
  - `BuildError` enum with thiserror derives
  - Variants: `BuildNotFound`, `InvalidBuildId`, `MonitoringFailed`, `MetricsUnavailable`, `DatabaseError`, `ProcessNotFound`, `OutputParsingFailed`
  - Implement `ShardsError` trait for `BuildError`
  - Add `error_code()` implementation
  - Mark user errors appropriately in `is_user_error()`

### Step 4: Add build monitoring configuration

- Extend `src/core/config.rs`:
  - Add `BuildMonitoringConfig` struct (metrics_sampling_interval_ms, log_retention_days, enabled_frameworks, max_log_snippet_lines)
  - Add to main `Config` struct
  - Add defaults: 500ms sampling, 30 days retention, all frameworks enabled, 50 lines max
  - Support env vars: `SHARDS_BUILD_METRICS_INTERVAL`, `SHARDS_BUILD_LOG_RETENTION_DAYS`

### Step 5: Extend session types with build tracking

- Modify `src/sessions/types.rs`:
  - Add optional fields to `Session`: `current_build_id: Option<BuildId>`, `last_build_status: Option<BuildStatus>`, `total_builds: u32`
  - Add Serde defaults for backward compatibility
  - Update session creation to initialize build tracking fields

### Step 6: Implement build storage operations

- Implement `src/builds/storage.rs`:
  - `BuildDatabase` struct (wrapper around PathBuf to `~/.shards/builds/`)
  - `init_database(path: &Path)` - create directory structure
  - `insert_build(db: &BuildDatabase, build: &BuildExecution)` - write JSON file
  - `update_build(db: &BuildDatabase, build: &BuildExecution)` - overwrite JSON file
  - `get_build(db: &BuildDatabase, id: BuildId)` - read JSON file
  - `list_builds_by_session(db: &BuildDatabase, session_id: &str)` - list files in session directory
  - `query_builds(db: &BuildDatabase, filters: &BuildQueryFilters)` - filter and sort builds
  - `cleanup_old_builds(db: &BuildDatabase, retention_days: u32)` - delete old build records
- File structure: `~/.shards/builds/<session_id>/<build_id>.json`

### Step 7: Implement build output parser framework

- Implement `src/builds/parser.rs`:
  - `BuildFramework` enum (Cargo, Npm, PyTest, Maven, Gradle, Make, Generic)
  - `detect_framework(command: &str) -> BuildFramework` - detect from command string
  - `ParseResult` enum (StageTransition(BuildStage), ErrorDetected(BuildErrorContext), ProgressUpdate(String), NoMatch)
  - `trait OutputParser` with `parse_line(&self, line: &str) -> ParseResult`
  - `CargoParser` implementation:
    - Regex for "Compiling <crate> v<version>" → `BuildStage::Compiling`
    - Regex for "Running <test>" → `BuildStage::Testing`
    - Regex for "Finished <profile>" → `BuildStage::Completed`
    - Error parsing: "error[E<code>]: <message>" → `BuildErrorContext`
  - `NpmParser` implementation:
    - "npm run build" detection
    - Stage detection from npm output
    - Error parsing for npm/webpack errors
  - `GenericParser` fallback: minimal stage detection, basic error capture

### Step 8: Implement build operations (stage detection & metrics)

- Implement `src/builds/operations.rs`:
  - `detect_build_stage(line: &str, parser: &dyn OutputParser) -> Option<BuildStage>`
  - `parse_error_context(output: &str, parser: &dyn OutputParser) -> Option<BuildErrorContext>`
  - `sample_process_metrics(pid: Pid) -> Result<MetricsSample, ProcessError>` - wrapper around existing process metrics
  - `calculate_metrics_summary(samples: &[MetricsSample]) -> BuildMetrics` - calculate peak/average
  - `extract_log_snippet(output: &str, max_lines: usize) -> String` - last N lines
  - `determine_build_outcome(status: &BuildStatus, error_context: Option<&BuildErrorContext>) -> BuildOutcome`

### Step 9: Implement build monitoring worker

- Implement `src/builds/monitor.rs`:
  - `BuildMonitor` struct (build_id, pid, parser, database, config, metrics_samples, current_stage, output_buffer)
  - `start_monitoring(build_id: BuildId, pid: Pid, command: &str, config: &Config) -> JoinHandle<Result<(), BuildError>>` - spawn background thread
  - Background loop logic:
    1. Read process stdout/stderr (non-blocking)
    2. Parse each line with framework-specific parser
    3. Detect stage transitions → update database → emit `build.stage_transition` event
    4. Detect errors → capture context → update database
    5. Sample metrics periodically (configurable interval)
    6. Check if process is still running
    7. On completion: calculate final metrics → persist final state → emit `build.completed` event
  - `stop_monitoring(handle: JoinHandle)` - graceful shutdown

### Step 10: Implement build handler (CRUD operations)

- Implement `src/builds/handler.rs`:
  - `start_build_monitoring(session_id: &str, command: &str, pid: Pid, config: &Config) -> Result<BuildId, BuildError>`:
    - Generate BuildId
    - Create BuildExecution record (status: Running, started_at: now)
    - Persist to database
    - Spawn monitor worker
    - Emit `build.started` event
    - Return BuildId
  - `stop_build_monitoring(build_id: BuildId) -> Result<BuildExecution, BuildError>`:
    - Stop monitor worker
    - Load final BuildExecution from database
    - Emit `build.completed` or `build.failed` event
    - Return final state
  - `get_build_status(build_id: BuildId) -> Result<BuildExecution, BuildError>`:
    - Load from database
    - Return current state
  - `list_builds(session_id: Option<&str>, limit: usize) -> Result<Vec<BuildExecution>, BuildError>`:
    - Query database with filters
    - Sort by started_at descending
    - Return limited results
  - `get_build_metrics(build_id: BuildId) -> Result<BuildMetrics, BuildError>`:
    - Load build from database
    - Return metrics field

### Step 11: Integrate build monitoring into session lifecycle

- Modify `src/sessions/handler.rs`:
  - In `create_session()`, after spawning terminal:
    - Detect if command is a build command (contains "build", "cargo", "npm", "pytest", etc.)
    - If yes, call `builds::handler::start_build_monitoring()`
    - Store returned `BuildId` in session's `current_build_id` field
    - Emit `session.build_monitoring_enabled` event
  - In `destroy_session()`, before killing process:
    - If `session.current_build_id` is Some, call `builds::handler::stop_build_monitoring()`
    - Emit `session.build_monitoring_stopped` event
  - In `restart_session()`, handle active build monitoring gracefully

### Step 12: Extend health system with build status

- Modify `src/health/types.rs`:
  - Extend `HealthStatus` enum: add `Compiling`, `Testing`, `BuildFailed`, `BuildSucceeded` variants
  - Add to `HealthMetrics` struct: `current_build_stage: Option<BuildStage>`, `build_progress_percent: Option<u8>`, `last_build_outcome: Option<BuildOutcome>`
  - Add status icons: `🔨` (Compiling), `🧪` (Testing), `✅` (BuildSucceeded), `❌` (BuildFailed)

- Modify `src/health/operations.rs`:
  - Update `calculate_health_status()` to check for active build:
    - If session has `current_build_id`, query build status
    - Map `BuildStage` to `HealthStatus`: Compiling → Compiling, Testing → Testing, etc.
    - Include build progress if available (future enhancement: percentage based on stage)
  - Implement `enrich_with_build_status(session: &Session, metrics: &mut HealthMetrics)`:
    - Query current build status if `session.current_build_id` is Some
    - Set `current_build_stage`, `build_progress_percent`, `last_build_outcome`

- Modify `src/health/handler.rs`:
  - In `enrich_session_with_metrics()`, call `operations::enrich_with_build_status()`
  - Emit `health.build_status_checked` event

### Step 13: Add build CLI commands

- Modify `src/cli/app.rs`:
  - Add `builds` subcommand to clap configuration
  - Subcommands: `list`, `show <build-id>`, `stats <session-id>`, `cleanup`
  - Options: `--session <session-id>`, `--limit <n>`, `--status <status>`, `--retention-days <n>`

- Modify `src/cli/commands.rs`:
  - Implement `handle_builds_list(session_id: Option<&str>, limit: usize)`:
    - Call `builds::handler::list_builds()`
    - Format output with `table::format_builds_table()`
    - Display: build ID (short), session, command, duration, status, started at
  - Implement `handle_builds_show(build_id: BuildId)`:
    - Call `builds::handler::get_build_status()`
    - Display detailed view: all fields, stage transitions with durations, metrics summary, error context if failed
  - Implement `handle_builds_stats(session_id: &str)`:
    - Query all builds for session
    - Calculate aggregate stats: total builds, success rate, average duration, slowest/fastest builds
  - Implement `handle_builds_cleanup(retention_days: u32)`:
    - Call `storage::cleanup_old_builds()`
    - Report number of builds deleted

- Modify `src/cli/table.rs`:
  - Add `format_builds_table(builds: &[BuildExecution]) -> String`:
    - Columns: ID (first 8 chars), Session (short), Duration, Status (icon + text), Started At
    - Color coding: green (Success), red (Failed), yellow (Running), gray (Timeout)

### Step 14: Add structured logging events

- Add event logging throughout build lifecycle:
  - `build.started` (build_id, session_id, command, framework) in `handler::start_build_monitoring()`
  - `build.stage_transition` (build_id, from_stage, to_stage, stage_duration_ms) in `monitor.rs` background loop
  - `build.metrics_sampled` (build_id, cpu_percent, memory_mb, sample_count) in `monitor.rs` (use debug level)
  - `build.error_detected` (build_id, error_type, file_path, line_number, message) in `monitor.rs` error parsing
  - `build.completed` (build_id, total_duration_ms, outcome, peak_cpu, peak_memory) in `monitor.rs` completion
  - `build.failed` (build_id, failure_reason, error_context) in `monitor.rs` failure path
  - `build.monitoring_stopped` (build_id, reason) in `handler::stop_build_monitoring()`
  - `build.cleanup_completed` (deleted_count, retention_days) in cleanup operation

### Step 15: Write unit tests for build types

- Create `tests/builds/test_types.rs`:
  - Test `BuildId::new()` generates valid UUIDs
  - Test `BuildId` serialization/deserialization (JSON roundtrip)
  - Test `BuildExecution` serialization with RFC3339 timestamps
  - Test `BuildStage` enum transitions (valid/invalid)
  - Test `BuildMetrics` calculation (peak/average from samples)
  - Test `BuildErrorContext` creation and formatting
  - Mark all tests with `#[pytest.mark.unit]` (note: in Rust use `#[test]` attribute)

### Step 16: Write unit tests for build operations

- Create `tests/builds/test_operations.rs`:
  - Test `detect_build_stage()` with cargo output samples
  - Test `detect_build_stage()` with npm output samples
  - Test `parse_error_context()` with cargo error messages
  - Test `parse_error_context()` with npm error messages
  - Test `calculate_metrics_summary()` with sample data
  - Test `extract_log_snippet()` with various line counts
  - Test `determine_build_outcome()` with different scenarios
  - Mock process operations for isolation

### Step 17: Write unit tests for output parsers

- Create `tests/builds/test_parser.rs`:
  - Test `detect_framework()` with various commands (cargo build, npm run build, pytest, etc.)
  - Test `CargoParser::parse_line()` with "Compiling" messages → StageTransition(Compiling)
  - Test `CargoParser::parse_line()` with "error[E0425]" → ErrorDetected
  - Test `NpmParser::parse_line()` with webpack output
  - Test `GenericParser` fallback behavior
  - Test parser with multi-line output sequences
  - Test parser with real captured build logs (test fixtures)

### Step 18: Write unit tests for build storage

- Create `tests/builds/test_storage.rs`:
  - Test `init_database()` creates directory structure
  - Test `insert_build()` writes JSON file correctly
  - Test `update_build()` overwrites existing build
  - Test `get_build()` loads JSON correctly
  - Test `list_builds_by_session()` returns builds in correct order
  - Test `query_builds()` with filters (status, date range)
  - Test `cleanup_old_builds()` deletes builds older than retention period
  - Use temp directories for test isolation

### Step 19: Write unit tests for build handler

- Create `tests/builds/test_handler.rs`:
  - Mock database and monitor dependencies
  - Test `start_build_monitoring()` creates build record
  - Test `stop_build_monitoring()` finalizes build state
  - Test `get_build_status()` returns current state
  - Test `list_builds()` with various filters
  - Test `get_build_metrics()` returns metrics summary
  - Test error handling (build not found, database errors)

### Step 20: Write integration test for full build monitoring

- Create `tests/integration/test_build_monitoring.rs`:
  - Mark with `#[test]` and integration test configuration
  - Full workflow test:
    1. Create a test session with a build command (use cargo build in a temp project)
    2. Start build monitoring
    3. Wait for build to complete
    4. Verify build record exists in database
    5. Verify metrics were sampled (CPU/memory samples present)
    6. Verify stage transitions were recorded
    7. Query build status via handler
    8. Verify structured logs contain all expected events
    9. Check health system shows build status
    10. Cleanup: destroy session, verify monitoring stopped

### Step 21: Run validation commands

- Execute linting: `cargo clippy -- -D warnings`
- Execute type checking: `cargo check`
- Execute unit tests: `cargo test --lib`
- Execute integration tests: `cargo test --test '*'`
- Verify all tests pass with zero regressions
- Check test coverage with `cargo tarpaulin` (if available)

### Step 22: Manual testing and validation

- Start the shards CLI: `cargo run --`
- Create a test session with a build command: `shards create test-build --agent kiro` (or manually set command to "cargo build")
- Monitor build progress: `shards builds list`
- Check build details: `shards builds show <build-id>`
- Verify health shows build status: `shards health`
- Verify structured logs show build events: check output for `build.started`, `build.stage_transition`, `build.completed`
- Test with failed build (introduce compilation error): verify error context captured
- Test cleanup: `shards builds cleanup --retention-days 0` (should delete all builds)
- Destroy session: `shards destroy test-build`
- Verify final build state persisted

### Step 23: Documentation and cleanup

- Add module-level documentation to `src/builds/mod.rs` with usage examples
- Add docstrings to all public functions (Google-style)
- Update README.md with new build monitoring features
- Add example output to CLI help text
- Document configuration options in project documentation
- Create a BUILDS.md file with architecture documentation and examples

## Testing Strategy

See existing Shards testing patterns for consistency. Follow Rust testing conventions with `#[test]` attributes and `cargo test`.

### Unit Tests

**Module: builds/types** (`tests/builds/test_types.rs`)
- Test BuildId generation and validation
- Test BuildExecution serialization/deserialization
- Test BuildMetrics calculations (peak, average, percentiles)
- Test BuildStage enum ordering and transitions
- Test BuildErrorContext creation from various error formats
- Test timestamp handling (RFC3339 format)

**Module: builds/operations** (`tests/builds/test_operations.rs`)
- Test stage detection with real cargo/npm output samples
- Test error parsing with various error message formats
- Test metrics sampling (mock sysinfo)
- Test log snippet extraction
- Test build outcome determination logic
- Mock all external dependencies (process, filesystem)

**Module: builds/parser** (`tests/builds/test_parser.rs`)
- Test framework detection from commands
- Test CargoParser with comprehensive cargo output (compiling, linking, running tests, errors)
- Test NpmParser with webpack/vite output
- Test GenericParser fallback behavior
- Test multi-line error message parsing
- Use test fixtures with real captured build logs

**Module: builds/storage** (`tests/builds/test_storage.rs`)
- Test database initialization
- Test CRUD operations (create, read, update, delete)
- Test query operations (by session, by status, by date range)
- Test indexing correctness
- Test cleanup operations (delete old builds)
- Test concurrent access (if applicable)
- Use temp directories for isolation

**Module: builds/handler** (`tests/builds/test_handler.rs`)
- Mock monitor and storage dependencies
- Test start_build_monitoring creates records correctly
- Test stop_build_monitoring finalizes state
- Test list_builds with various filters
- Test get_build_status with active/completed builds
- Test error handling paths
- Verify structured logging events are emitted

**Module: builds/monitor** (`tests/builds/test_monitor.rs`)
- Mock process output streams
- Test output parsing loop
- Test stage transition detection
- Test metrics sampling intervals
- Test error detection and context capture
- Test graceful shutdown
- Test process exit handling

### Integration Tests

**Full Build Monitoring Workflow** (`tests/integration/test_build_monitoring.rs`)
- Create a temporary Rust project with Cargo.toml
- Start a shards session with "cargo build" command
- Start build monitoring
- Verify build record created in database
- Wait for build completion
- Verify final state: BuildStatus::Succeeded, all stages recorded, metrics collected
- Query build via handler: verify all fields populated
- Check structured logs: verify all events present with correlation IDs
- Verify health system integration: health status reflects build state
- Cleanup: destroy session, verify monitoring stopped cleanly

**Build Failure Handling** (`tests/integration/test_build_failure.rs`)
- Create a temporary Rust project with compilation error
- Start build monitoring
- Wait for build failure
- Verify BuildStatus::Failed
- Verify BuildOutcome::CompilationError
- Verify BuildErrorContext captured: file path, line number, error message
- Verify log snippet contains error output

**Multi-Stage Build** (`tests/integration/test_multi_stage_build.rs`)
- Create a project with tests (cargo build + cargo test)
- Monitor full build+test cycle
- Verify stage transitions: Compiling → Testing → Completed
- Verify stage durations recorded
- Verify metrics sampled across all stages

### Edge Cases

**Build Monitor Edge Cases**:
- Process exits immediately (before monitoring starts)
- Process exits during monitoring (normal termination)
- Process killed externally (SIGKILL) during build
- Very long build (hours) - verify metrics sampling doesn't cause memory issues
- Build with no output (silent build) - verify graceful handling
- Build with massive output (GB of logs) - verify buffer limits
- Concurrent builds in same session (not supported initially, should error gracefully)

**Parser Edge Cases**:
- Output with ANSI color codes (strip before parsing)
- Output with progress bars (carriage returns, overwriting)
- Output with unicode characters
- Output with mixed stdout/stderr ordering
- Output in non-English locale (error messages in different languages)

**Storage Edge Cases**:
- Database directory doesn't exist (should auto-create)
- Database directory not writable (should error gracefully)
- Corrupted JSON file (should log warning and skip)
- Very large number of builds (thousands) - verify query performance
- Concurrent writes to same build (monitor updating while handler reading)

**Health Integration Edge Cases**:
- Session with no builds (should show non-build health status)
- Session with crashed build process (should show BuildFailed)
- Session with hanging build (should show appropriate status based on last activity)
- Multiple sessions with builds (should aggregate correctly)

## Acceptance Criteria

The Build Execution Monitoring System is considered complete when:

1. **Build Lifecycle Tracking**: The system successfully tracks builds from start to completion, recording all stages (Initializing, Compiling, Testing, Packaging, Completed/Failed) with accurate timestamps and durations.

2. **Metrics Collection**: CPU and memory metrics are sampled at configurable intervals (default 500ms) throughout build execution, with peak and average values calculated and stored.

3. **Failure Detection**: Build failures are automatically detected and categorized (CompilationError, TestFailure, Timeout, DependencyError, etc.) with relevant error context captured (file path, line number, error message, log snippet).

4. **Database Persistence**: All build executions are persisted to `~/.shards/builds/<session_id>/<build_id>.json` with efficient querying by session, status, and date range.

5. **Health Integration**: The health monitoring system displays build-specific status (Compiling, Testing, BuildSucceeded, BuildFailed) with current stage and progress indicators where applicable.

6. **CLI Interface**: Users can list builds (`shards builds list`), view build details (`shards builds show <id>`), query build stats (`shards builds stats <session>`), and cleanup old builds (`shards builds cleanup --retention-days <n>`).

7. **Structured Logging**: All build events (`build.started`, `build.stage_transition`, `build.completed`, `build.failed`) are logged with structured fields including correlation IDs (session_id, build_id) for audit trails.

8. **Framework Support**: The system correctly parses output from Cargo and npm builds, with extensibility for additional frameworks (PyTest, Maven, Gradle, Make).

9. **Session Integration**: Build monitoring automatically starts when a session executes a detected build command, and stops cleanly when the session is destroyed.

10. **Test Coverage**: All modules have corresponding unit tests in `tests/builds/` with 100% of critical paths covered, and integration tests verify end-to-end workflows with zero regressions in existing functionality.

11. **Documentation**: All public functions have Google-style docstrings, module-level documentation explains architecture, and user-facing documentation includes examples and configuration options.

12. **Performance**: Build monitoring adds negligible overhead (<2% CPU/memory) to build processes, metrics sampling doesn't cause memory leaks, and database queries complete in <100ms for typical datasets (1000s of builds).

## Validation Commands

Execute every command to validate the feature works correctly with zero regressions.

**Rust-specific validation commands:**

```bash
# 1. Lint check - must pass with no warnings
cargo clippy -- -D warnings

# 2. Type check - must pass
cargo check

# 3. Format check - code must be formatted
cargo fmt -- --check

# 4. Build check - must compile successfully
cargo build

# 5. Unit tests - all tests must pass
cargo test --lib --verbose

# 6. Integration tests - all tests must pass
cargo test --test '*' --verbose

# 7. Full test suite - must pass with zero failures
cargo test --verbose

# 8. Documentation tests - ensure doc examples compile
cargo test --doc

# 9. Documentation generation - must succeed
cargo doc --no-deps
```

**Manual validation (run after compilation):**

```bash
# 10. Start a test session with a build command
cargo run -- create test-build --agent claude
# Manually verify session starts and monitoring begins

# 11. List active builds
cargo run -- builds list
# Verify output shows the test build with status

# 12. Check build details
cargo run -- builds show <build-id>
# Replace <build-id> with actual ID from previous command
# Verify all fields populated correctly

# 13. Check health system integration
cargo run -- health
# Verify health status shows build-specific status (Compiling, Testing, etc.)

# 14. Test build stats
cargo run -- builds stats test-build
# Verify aggregate statistics calculated correctly

# 15. Test failed build scenario
# Create a temp Rust project with compilation error
# Run monitoring and verify error context captured

# 16. Test cleanup
cargo run -- builds cleanup --retention-days 0
# Verify old builds deleted, report shows count

# 17. Destroy test session
cargo run -- destroy test-build
# Verify build monitoring stopped cleanly

# 18. Verify structured logs
# Check terminal output or log files for build events:
# - build.started
# - build.stage_transition
# - build.completed
# - build.failed (in failure scenario)
# Verify all events have correlation IDs (session_id, build_id)
```

**Required validation (zero failures):**
- ✅ Clippy passes with no warnings
- ✅ All unit tests pass
- ✅ All integration tests pass
- ✅ Manual testing confirms build lifecycle tracking works
- ✅ Health system shows build status correctly
- ✅ CLI commands produce expected output
- ✅ Structured logs contain all expected events
- ✅ No regressions in existing Shards functionality (session, health, process commands)

## Notes

### Implementation Priorities

**MVP Scope (Phase 1)**: Focus on Cargo support only initially to validate the architecture. Extend to npm/other frameworks once proven.

**Future Enhancements**:
- Real-time progress percentage based on expected stage durations
- Build duration predictions based on historical data
- Automatic performance regression detection (compare build durations to baseline)
- Build artifact tracking (output file sizes, locations)
- Build cache effectiveness metrics
- Parallel build support (multiple concurrent builds per session)
- Web dashboard for build visualization
- Prometheus/metrics export for production monitoring
- Alerting/notifications for build failures

### Architectural Considerations

**Why JSON files over embedded database**:
- Simplicity for MVP (no additional dependencies like `sled`)
- Easy to inspect/debug (human-readable)
- Sufficient performance for expected scale (100s-1000s of builds)
- Can migrate to embedded DB later if needed without API changes

**Why observer pattern for monitoring**:
- Non-invasive: doesn't require process instrumentation
- Works with any build tool (cargo, npm, make, etc.)
- Consistent with existing Shards monitoring approach
- Easy to test (mock output streams)

**Why separate monitor worker thread**:
- Keeps build monitoring isolated from session lifecycle
- Allows async/non-blocking output processing
- Graceful degradation if monitoring fails (session continues)
- Clean shutdown when session destroyed

### Configuration Defaults Rationale

- **Metrics sampling interval: 500ms** - Balance between granularity and overhead
- **Log retention: 30 days** - Sufficient for debugging recent builds, prevents unbounded growth
- **Max log snippet: 50 lines** - Captures relevant error context without excessive storage

### Library Considerations

**uuid crate**: Use v4 (random) UUIDs for build IDs. v7 (timestamp-ordered) could be useful for time-based queries, but adds complexity. Can switch later if needed.

**sysinfo crate**: Already in use, perfect for process metrics sampling. No additional dependencies needed.

**tracing crate**: Already in use for structured logging. Build events fit naturally into existing patterns.

### Testing Notes

- Use `#[test]` attributes, not pytest markers (Rust convention)
- Use `#[ignore]` for slow tests if needed
- Integration tests go in `tests/` directory (separate from `src/`)
- Use `tempfile` crate (already in Cargo.toml) for temp directories in storage tests
- Mock external dependencies (process, filesystem) in unit tests
- Use real processes in integration tests for end-to-end validation

### Development Tips

1. Start with types and errors (compile first, run later)
2. Implement storage operations before monitoring (test persistence independently)
3. Use manual testing with `cargo build` in a temp project to validate parsers
4. Add logging early (helps with debugging monitoring loop)
5. Test process exit handling carefully (race conditions possible)
6. Use structured logging consistently (every major operation)
7. Follow existing Shards patterns (study sessions module as template)

### Resources Used

This plan incorporates best practices from:
- Datadog CI/CD monitoring patterns
- Tokio metrics collection patterns
- Real-time progress tracking research (20% schedule overrun reduction)
- Existing Shards architecture (session management, health monitoring, structured logging)

All research links are provided in the "Relevant Research & Documentation" section above.
