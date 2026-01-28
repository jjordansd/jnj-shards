# Feature: Ralph Loop Core Engine

## Feature Description

The Ralph Loop Core Engine is an autonomous work order processing system that continuously monitors for new work orders (PRD user stories), executes them with proper error handling, and provides feedback. This core engine will serve as the foundation for Shards' autonomous feature implementation capabilities, allowing AI agents to work through complex multi-step features independently.

The engine implements a robust task queue with state management, execution tracking, retry logic with exponential backoff, and comprehensive logging. It integrates seamlessly with Shards' existing vertical slice architecture and session management system.

## User Story

As a **developer using Shards**
I want to **create a PRD and let Ralph autonomously implement all user stories**
So that **I can focus on high-level design while the system handles the implementation details with proper error handling and progress tracking**

## Problem Statement

Currently, the Ralph Loop system exists as shell scripts (`.archon/workflows/ralph-fresh.yaml`, `scripts/ralph-loop.sh`) that orchestrate AI agent execution externally. This approach has several limitations:

1. **No native integration** - Ralph runs as an external script rather than a first-class Shards feature
2. **Limited error recovery** - Shell scripts lack sophisticated error handling and retry mechanisms
3. **No state persistence** - Work order state is tracked in JSON files but not managed by a robust engine
4. **Manual orchestration** - Users must manually invoke Ralph scripts and monitor progress
5. **No feedback loop** - Limited visibility into execution state, errors, and progress metrics
6. **Poor resource management** - No integration with Shards' port allocation, process tracking, or session management

These limitations prevent Ralph from being a production-ready autonomous implementation system and create friction for users wanting to leverage AI-driven development workflows.

## Solution Statement

Build a native Rust-based Ralph Loop Core Engine that:

1. **Integrates with Shards architecture** - Uses vertical slice architecture, follows established patterns
2. **Manages work order lifecycle** - Discovers, queues, executes, validates, and completes work orders
3. **Provides robust error handling** - Retry logic with exponential backoff, error classification, graceful degradation
4. **Tracks execution state** - Persistent state management using type-state pattern for compile-time safety
5. **Offers comprehensive feedback** - Structured logging, progress metrics, health monitoring integration
6. **Coordinates with sessions** - Leverages existing session management, port allocation, and process tracking

The engine will be implemented as a new vertical slice (`src/ralph/`) following existing Shards patterns, with a clear separation between orchestration (handlers), business logic (operations), and data types.

## Relevant Files

### Existing Core Infrastructure

- **`src/core/config.rs`** (lines 1-150)
  - Configuration hierarchy pattern for loading Ralph-specific config
  - Will extend with `RalphConfig` section for max iterations, retry policies, etc.

- **`src/core/errors.rs`** (lines 1-50)
  - `ShardsError` trait definition for error handling
  - Will create `RalphError` implementing this trait

- **`src/core/logging.rs`** (lines 1-100)
  - Structured logging with event naming conventions
  - Will use for Ralph events: `ralph.work_order.execute_started`, etc.

- **`src/core/types.rs`** (lines 1-80)
  - Core types like `ShardsConfig`
  - Will reference for consistency

### Session Management (Reference Pattern)

- **`src/sessions/handler.rs`** (lines 1-250)
  - **Why relevant**: Demonstrates handler/operations split, orchestration pattern
  - Shows how to validate → execute → track → persist operations
  - Pattern for creating work orders in Ralph: validate PRD → execute story → track progress → persist state

- **`src/sessions/operations.rs`** (lines 1-350)
  - **Why relevant**: Pure business logic without I/O for testability
  - Shows validation patterns, state transitions
  - Will mirror for Ralph work order operations

- **`src/sessions/types.rs`** (lines 1-180)
  - **Why relevant**: Session type with status enum, timestamps, resource tracking
  - Pattern for `WorkOrder` type: id, status, priority, dependencies, timestamps

- **`src/sessions/errors.rs`** (lines 1-80)
  - **Why relevant**: Error enum pattern with codes and user error classification
  - Template for `RalphError` enum

### Process & Health Monitoring (Integration Points)

- **`src/process/operations.rs`** (lines 1-200)
  - **Why relevant**: Process tracking with PID, name, start time validation
  - Ralph will use to track agent processes executing work orders

- **`src/health/handler.rs`** (lines 1-250)
  - **Why relevant**: Health monitoring with metrics collection
  - Will integrate Ralph work order health metrics

### Terminal & Git (Integration Points)

- **`src/terminal/handler.rs`** (lines 1-300)
  - **Why relevant**: Terminal spawning with retry logic and exponential backoff
  - Pattern for Ralph work order execution retries

- **`src/git/operations.rs`** (lines 1-200)
  - **Why relevant**: Git worktree operations, branch validation
  - Ralph will validate PRD directories exist in correct worktree

### CLI (User Interface)

- **`src/cli/commands.rs`** (lines 1-150)
  - **Why relevant**: Command structure with clap
  - Will add Ralph commands: `ralph start`, `ralph status`, `ralph stop`

### h3 New Files

**Ralph Core Engine Module** (`src/ralph/`)

- **`src/ralph/mod.rs`** - Public API exports
- **`src/ralph/handler.rs`** - Orchestration: discover PRDs, execute work orders, coordinate with sessions
- **`src/ralph/operations.rs`** - Pure business logic: validate work orders, compute next task, update state
- **`src/ralph/types.rs`** - Core types: `WorkOrder`, `WorkOrderStatus`, `PRD`, `UserStory`, `RalphEngine`
- **`src/ralph/errors.rs`** - Ralph-specific errors: `RalphError` enum with error codes
- **`src/ralph/queue.rs`** - Task queue management: priority queue, dependency resolution
- **`src/ralph/execution.rs`** - Work order execution: spawn agent, monitor progress, handle results
- **`src/ralph/retry.rs`** - Retry logic: exponential backoff, retry policies, failure classification
- **`src/ralph/state.rs`** - State persistence: save/load engine state, work order tracking

**Tests** (`tests/ralph/`)

- **`tests/ralph/test_operations.rs`** - Unit tests for pure business logic
- **`tests/ralph/test_queue.rs`** - Unit tests for queue operations
- **`tests/ralph/test_retry.rs`** - Unit tests for retry logic
- **`tests/integration/test_ralph_engine.rs`** - Integration test for full Ralph loop

**CLI Integration**

- Extend `src/cli/commands.rs` to add Ralph subcommands
- Update `src/main.rs` to wire Ralph module

**Documentation**

- **`docs/ralph-engine-architecture.md`** - Architecture overview, design decisions
- **`docs/ralph-api.md`** - API documentation for Ralph engine

## Relevant research docstring

### Rust Task Queue & Async Patterns

- [rust-task-queue - High-performance Redis-backed task queue](https://github.com/longbowou/rust-task-queue)
  - Enhanced auto-scaling and intelligent async task spawning
  - Pattern: Multidimensional scaling triggers, advanced backpressure management

- [deadqueue - Dead simple async queue](https://github.com/bikeshedder/deadqueue)
  - Resizable queues with dynamic adjustment
  - Pattern: Choose between limited and unlimited queues based on load

- [Tokio Runtime Optimization](https://tokio.rs/blog/2019-10-scheduler)
  - Scheduler optimization for minimal overhead
  - Pattern: Limit concurrent processors performing steal operations

- [Implementing an Asynchronous Queue Manager in Rust](https://rodent.club/queue-manager/)
  - Practical async queue implementation patterns
  - Pattern: Channel-based work distribution with Tokio mpsc

### Error Handling & Retry Logic

- [tokio-retry - Extensible async retry behaviours](https://docs.rs/tokio-retry)
  - Standard library for retry patterns with Tokio
  - Pattern: Exponential backoff with configurable attempts

- [Building Resilient Retry Logic in Rust](https://medium.com/@adamszpilewicz/building-resilient-retry-logic-in-rust-timeouts-backoffs-and-best-practices-4d5a61c42348)
  - Best practices for timeouts, backoffs, and resilient retries
  - Pattern: Intelligent retry loops that avoid crash-or-freeze scenarios

- [futures-retry crate](https://crates.io/crates/futures-retry)
  - Retry capabilities for futures and streams
  - Pattern: Composable retry strategies for async operations

- [Error Types and Propagation - Tokio](https://app.studyraid.com/en/read/10838/332174/error-types-and-propagation)
  - Error handling patterns in async Rust
  - Pattern: Error type design for propagation in async contexts

### State Management Patterns

- [Pretty State Machine Patterns in Rust](https://hoverbear.org/blog/rust-state-machine-pattern/)
  - Enum-based state machine patterns
  - Pattern: Natural state variants as enums with transition logic

- [The Typestate Pattern in Rust](https://cliffle.com/blog/rust-typestate/)
  - Type-state pattern for compile-time state safety
  - Pattern: Move state properties to type level for compile-time checking

- [Mastering Rust State Management: 6 Production-Proven Patterns](https://elitedev.in/rust/mastering-rust-state-management-6-production-prov/)
  - Production patterns: type-state, enums, interior mutability, atomics
  - Pattern: Atomic state management for high-throughput systems

- [Generic Finite State Machines with Type State Pattern](https://medium.com/@alfred.weirich/generic-finite-state-machines-with-rusts-type-state-pattern-04593bba34a8)
  - FSM pattern for well-defined transitions
  - Pattern: Each state as distinct type, transitions enforced by type system

## Implementation Plan

### Phase 1: Foundation

**Goal**: Set up core Ralph module structure and fundamental types

Create the Ralph vertical slice with:
- Module structure matching Shards patterns (handler/operations/types/errors split)
- Core types: `WorkOrder`, `WorkOrderStatus`, `PRD`, `UserStory`
- Error types: `RalphError` implementing `ShardsError` trait
- Configuration: Extend `ShardsConfig` with `RalphConfig` section
- Logging: Define Ralph event naming conventions

This foundation provides the building blocks for the engine without external dependencies.

### Phase 2: Core Implementation

**Goal**: Implement the core Ralph Loop engine functionality

Build the engine components:
- **Queue management**: Priority queue with dependency resolution
- **State machine**: Type-state pattern for work order lifecycle (Pending → Executing → Completed/Failed)
- **Execution engine**: Coordinate work order execution with sessions and agents
- **Retry logic**: Exponential backoff with configurable retry policies
- **State persistence**: Save/load engine state to JSON files
- **Progress tracking**: Integration with existing progress.txt pattern

All components follow Shards patterns: pure operations, orchestrating handlers, structured logging.

### Phase 3: Integration

**Goal**: Integrate Ralph engine with existing Shards infrastructure

Connect Ralph to:
- **Session management**: Create sessions for work order execution
- **Process tracking**: Monitor agent processes executing work orders
- **Health monitoring**: Report Ralph engine health metrics
- **Git operations**: Validate PRD directories in correct worktrees
- **CLI commands**: Add `ralph start`, `ralph status`, `ralph stop`, `ralph cleanup`

Ensure Ralph feels like a native Shards feature, not a bolt-on.

## Step by Step Tasks

### Task 1: Create Ralph module structure

- Create `src/ralph/` directory
- Create `src/ralph/mod.rs` with module exports
- Create placeholder files: `handler.rs`, `operations.rs`, `types.rs`, `errors.rs`
- Add Ralph module to `src/lib.rs`
- Verify: `cargo check` passes with empty module

### Task 2: Define core types in `src/ralph/types.rs`

Define types following Shards patterns:

```rust
// Work order status using enum state machine
pub enum WorkOrderStatus {
    Pending,
    Executing { started_at: String, attempt: u32 },
    Completed { completed_at: String },
    Failed { failed_at: String, error: String, retry_count: u32 },
}

// Work order representing a PRD user story
pub struct WorkOrder {
    pub id: String,                    // Story ID (e.g., "US-001")
    pub prd_path: PathBuf,              // Path to PRD directory
    pub title: String,
    pub description: String,
    pub acceptance_criteria: Vec<String>,
    pub depends_on: Vec<String>,        // Dependency IDs
    pub priority: u32,
    pub status: WorkOrderStatus,
    pub created_at: String,
    pub notes: String,
}

// PRD representation
pub struct PRD {
    pub project: String,
    pub branch_name: String,
    pub description: String,
    pub user_stories: Vec<UserStory>,
}

// User story (maps to prd.json format)
pub struct UserStory {
    pub id: String,
    pub title: String,
    pub description: String,
    pub acceptance_criteria: Vec<String>,
    pub technical_notes: String,
    pub depends_on: Vec<String>,
    pub priority: u32,
    pub passes: bool,
    pub notes: String,
}

// Ralph engine configuration
pub struct RalphConfig {
    pub max_iterations: u32,
    pub retry_max_attempts: u32,
    pub retry_base_delay_ms: u64,
    pub retry_max_delay_ms: u64,
    pub work_order_timeout_secs: u64,
}

// Ralph engine state
pub struct RalphEngine {
    pub id: String,
    pub prd_path: PathBuf,
    pub work_orders: Vec<WorkOrder>,
    pub current_iteration: u32,
    pub max_iterations: u32,
    pub started_at: String,
    pub config: RalphConfig,
}
```

- Add Serde derives for JSON serialization
- Add builder patterns where appropriate
- Add Display implementations for human-readable output
- Create unit tests in `#[cfg(test)]` module

### Task 3: Define errors in `src/ralph/errors.rs`

Implement `RalphError` following Shards error pattern:

```rust
#[derive(Debug, thiserror::Error)]
pub enum RalphError {
    #[error("PRD not found at path: {path}")]
    PrdNotFound { path: String },

    #[error("Invalid PRD format: {message}")]
    InvalidPrd { message: String },

    #[error("Work order {id} not found")]
    WorkOrderNotFound { id: String },

    #[error("Dependency cycle detected: {cycle}")]
    DependencyCycle { cycle: String },

    #[error("Max iterations ({max}) reached")]
    MaxIterationsReached { max: u32 },

    #[error("Work order execution failed: {message}")]
    ExecutionFailed { message: String },

    #[error("All work orders blocked by dependencies")]
    AllWorkOrdersBlocked,

    #[error("State persistence failed: {message}")]
    StatePersistenceFailed { message: String },
}

impl ShardsError for RalphError {
    fn error_code(&self) -> &'static str {
        match self {
            RalphError::PrdNotFound { .. } => "RALPH_PRD_NOT_FOUND",
            RalphError::InvalidPrd { .. } => "RALPH_INVALID_PRD",
            RalphError::WorkOrderNotFound { .. } => "RALPH_WORK_ORDER_NOT_FOUND",
            RalphError::DependencyCycle { .. } => "RALPH_DEPENDENCY_CYCLE",
            RalphError::MaxIterationsReached { .. } => "RALPH_MAX_ITERATIONS",
            RalphError::ExecutionFailed { .. } => "RALPH_EXECUTION_FAILED",
            RalphError::AllWorkOrdersBlocked => "RALPH_ALL_BLOCKED",
            RalphError::StatePersistenceFailed { .. } => "RALPH_STATE_FAILED",
        }
    }

    fn is_user_error(&self) -> bool {
        matches!(
            self,
            RalphError::PrdNotFound { .. }
            | RalphError::InvalidPrd { .. }
            | RalphError::DependencyCycle { .. }
        )
    }
}
```

- Add unit tests for error codes and display messages
- Verify error trait implementation

### Task 4: Implement pure operations in `src/ralph/operations.rs`

Create pure business logic functions (no I/O):

```rust
// Validate PRD structure (pure)
pub fn validate_prd(prd: &PRD) -> Result<(), RalphError> {
    // Check for duplicate story IDs
    // Validate dependencies reference existing stories
    // Check for dependency cycles using topological sort
    // Validate priority values
}

// Find next work order to execute (pure)
pub fn find_next_work_order(
    work_orders: &[WorkOrder],
) -> Option<&WorkOrder> {
    // Filter: status == Pending
    // Filter: all dependencies have status == Completed
    // Sort by priority (lowest number = highest priority)
    // Return first or None
}

// Check if all work orders are complete (pure)
pub fn all_work_orders_complete(work_orders: &[WorkOrder]) -> bool {
    work_orders.iter().all(|wo| matches!(wo.status, WorkOrderStatus::Completed { .. }))
}

// Check if work order should retry (pure)
pub fn should_retry_work_order(
    work_order: &WorkOrder,
    max_retries: u32,
) -> bool {
    match &work_order.status {
        WorkOrderStatus::Failed { retry_count, .. } => *retry_count < max_retries,
        _ => false,
    }
}

// Calculate retry delay using exponential backoff (pure)
pub fn calculate_retry_delay(
    attempt: u32,
    base_delay_ms: u64,
    max_delay_ms: u64,
) -> u64 {
    let delay = base_delay_ms * 2u64.pow(attempt);
    delay.min(max_delay_ms)
}

// Update work order status (pure state transition)
pub fn transition_work_order_status(
    current: WorkOrderStatus,
    event: WorkOrderEvent,
) -> WorkOrderStatus {
    // Type-safe state transitions
    match (current, event) {
        (WorkOrderStatus::Pending, WorkOrderEvent::Start { attempt }) => {
            WorkOrderStatus::Executing { started_at: now_rfc3339(), attempt }
        }
        (WorkOrderStatus::Executing { .. }, WorkOrderEvent::Complete) => {
            WorkOrderStatus::Completed { completed_at: now_rfc3339() }
        }
        (WorkOrderStatus::Executing { .. }, WorkOrderEvent::Fail { error, retry_count }) => {
            WorkOrderStatus::Failed { failed_at: now_rfc3339(), error, retry_count }
        }
        _ => current, // Invalid transition, keep current state
    }
}
```

- Create comprehensive unit tests for each function
- Test edge cases: empty work orders, circular dependencies, etc.
- Mark tests with `#[test]` and group in `mod tests`

### Task 5: Implement queue management in `src/ralph/queue.rs`

Create work order queue with priority and dependency handling:

```rust
pub struct WorkOrderQueue {
    work_orders: Vec<WorkOrder>,
}

impl WorkOrderQueue {
    pub fn new(user_stories: Vec<UserStory>, prd_path: PathBuf) -> Self {
        // Convert user stories to work orders
        let work_orders = user_stories
            .into_iter()
            .map(|story| WorkOrder::from_user_story(story, &prd_path))
            .collect();

        Self { work_orders }
    }

    pub fn next(&mut self) -> Option<&mut WorkOrder> {
        // Use find_next_work_order operation
        // Return mutable reference for status updates
    }

    pub fn get_by_id(&self, id: &str) -> Option<&WorkOrder> {
        self.work_orders.iter().find(|wo| wo.id == id)
    }

    pub fn update_status(&mut self, id: &str, status: WorkOrderStatus) -> Result<(), RalphError> {
        // Update work order status
        // Log state transition
    }

    pub fn all_complete(&self) -> bool {
        all_work_orders_complete(&self.work_orders)
    }

    pub fn stats(&self) -> QueueStats {
        // Count by status: pending, executing, completed, failed
    }
}

pub struct QueueStats {
    pub total: usize,
    pub pending: usize,
    pub executing: usize,
    pub completed: usize,
    pub failed: usize,
}
```

- Add unit tests for queue operations
- Test priority ordering, dependency resolution
- Test edge cases: all blocked, all complete

### Task 6: Implement retry logic in `src/ralph/retry.rs`

Create retry policy and execution:

```rust
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
}

impl RetryPolicy {
    pub fn from_config(config: &RalphConfig) -> Self {
        Self {
            max_attempts: config.retry_max_attempts,
            base_delay_ms: config.retry_base_delay_ms,
            max_delay_ms: config.retry_max_delay_ms,
        }
    }

    pub fn should_retry(&self, work_order: &WorkOrder) -> bool {
        should_retry_work_order(work_order, self.max_attempts)
    }

    pub fn next_delay(&self, attempt: u32) -> Duration {
        let delay_ms = calculate_retry_delay(attempt, self.base_delay_ms, self.max_delay_ms);
        Duration::from_millis(delay_ms)
    }
}

// Classify errors as retryable or permanent
pub fn is_retryable_error(error: &str) -> bool {
    // Retryable: timeout, network, temporary failures
    // Not retryable: validation errors, dependency errors

    error.contains("timeout")
        || error.contains("network")
        || error.contains("temporary")
}
```

- Add unit tests for retry logic
- Test exponential backoff calculation
- Test error classification

### Task 7: Implement state persistence in `src/ralph/state.rs`

Create state save/load following Shards patterns:

```rust
pub fn save_engine_state(
    engine: &RalphEngine,
    state_dir: &Path,
) -> Result<(), RalphError> {
    // Create state directory if needed
    // Serialize engine to JSON
    // Use tempfile for atomic write
    // Log state save event
}

pub fn load_engine_state(
    state_path: &Path,
) -> Result<RalphEngine, RalphError> {
    // Read state file
    // Deserialize from JSON
    // Validate loaded state
    // Log state load event
}

pub fn update_prd_json(
    prd_path: &Path,
    work_order: &WorkOrder,
) -> Result<(), RalphError> {
    // Read prd.json
    // Update story passes status
    // Write back atomically
}

pub fn append_progress(
    prd_path: &Path,
    work_order: &WorkOrder,
    learnings: &str,
) -> Result<(), RalphError> {
    // Append to progress.txt
    // Format: ## [ISO Date] - [Story ID]: [Title]
    // Include files changed, learnings
}
```

- Add unit tests using tempdir for file operations
- Test atomic writes, backward compatibility
- Test error handling for corrupt files

### Task 8: Implement execution logic in `src/ralph/execution.rs`

Create work order execution orchestration:

```rust
pub fn execute_work_order(
    work_order: &WorkOrder,
    session: &Session,
    config: &RalphConfig,
) -> Result<ExecutionResult, RalphError> {
    // Log execution start

    // Read PRD context from prd.md
    // Read current progress from progress.txt
    // Build prompt for agent

    // Execute via session/agent (integrate with terminal handler)
    // Monitor execution with timeout
    // Capture output/results

    // Validate acceptance criteria
    // Run validation commands (cargo check, tests)

    // Log execution complete/failed
    // Return ExecutionResult
}

pub struct ExecutionResult {
    pub success: bool,
    pub output: String,
    pub validation_passed: bool,
    pub files_changed: Vec<PathBuf>,
    pub learnings: String,
}

pub fn validate_acceptance_criteria(
    work_order: &WorkOrder,
    result: &ExecutionResult,
) -> bool {
    // Check if acceptance criteria met
    // Run validation commands
    // Return true if all pass
}
```

- Integration with existing `terminal::handler::launch_agent`
- Use structured logging for all operations
- Handle timeouts gracefully

### Task 9: Implement main handler in `src/ralph/handler.rs`

Create orchestration layer tying everything together:

```rust
pub fn start_ralph_engine(
    prd_path: PathBuf,
    config: &ShardsConfig,
) -> Result<(), Box<dyn ShardsError>> {
    // Log engine start

    // Load or initialize engine state
    // Load PRD from prd_path
    // Validate PRD structure

    // Create work order queue
    // Initialize retry policy

    // Main loop
    while current_iteration < max_iterations {
        // Find next work order
        // If none: check if all complete or all blocked
        // If all complete: create PR, exit success
        // If all blocked: exit error

        // Execute work order
        // Handle result (complete/retry/fail)
        // Update state
        // Persist to files

        // Increment iteration
    }

    // Log engine stop
}

pub fn get_ralph_status(
    prd_path: PathBuf,
) -> Result<EngineStatus, Box<dyn ShardsError>> {
    // Load engine state
    // Return current status, progress
}

pub fn stop_ralph_engine(
    prd_path: PathBuf,
) -> Result<(), Box<dyn ShardsError>> {
    // Stop gracefully
    // Save state
    // Stop any executing work order
}
```

- Implement complete loop orchestration
- Use all operations and components
- Structured logging for all events
- Error handling and recovery

### Task 10: Extend configuration in `src/core/config.rs`

Add Ralph configuration section:

```rust
#[derive(Debug, Clone, Deserialize)]
pub struct ShardsConfig {
    // ... existing fields

    #[serde(default)]
    pub ralph: RalphConfig,
}

impl Default for RalphConfig {
    fn default() -> Self {
        Self {
            max_iterations: 20,
            retry_max_attempts: 3,
            retry_base_delay_ms: 1000,
            retry_max_delay_ms: 8000,
            work_order_timeout_secs: 300,
        }
    }
}
```

- Add to config.toml loading
- Document configuration options
- Add validation

### Task 11: Add CLI commands in `src/cli/commands.rs`

Add Ralph subcommands:

```rust
#[derive(Subcommand)]
enum Commands {
    // ... existing commands

    /// Start Ralph engine to process PRD work orders
    RalphStart {
        /// Path to PRD directory
        prd_path: PathBuf,

        /// Maximum iterations
        #[arg(long)]
        max_iterations: Option<u32>,
    },

    /// Get Ralph engine status
    RalphStatus {
        /// Path to PRD directory
        prd_path: PathBuf,
    },

    /// Stop Ralph engine
    RalphStop {
        /// Path to PRD directory
        prd_path: PathBuf,
    },
}
```

- Wire commands to handlers
- Add proper output formatting
- Add help text

### Task 12: Create unit tests in `tests/ralph/test_operations.rs`

Test pure business logic:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_next_work_order_returns_highest_priority() {
        // Create work orders with different priorities
        // Assert correct order selection
    }

    #[test]
    fn test_find_next_work_order_respects_dependencies() {
        // Create work orders with dependencies
        // Assert blocked work orders not selected
    }

    #[test]
    fn test_validate_prd_detects_circular_dependencies() {
        // Create PRD with circular dependencies
        // Assert validation fails with DependencyCycle error
    }

    #[test]
    fn test_calculate_retry_delay_exponential_backoff() {
        // Test delay calculation for attempts 0-5
        // Assert exponential growth up to max
    }

    #[test]
    fn test_work_order_status_transitions() {
        // Test valid state transitions
        // Test invalid transitions are rejected
    }
}
```

- Mark with `#[pytest.mark.unit]` equivalent (just `#[test]` in Rust)
- Comprehensive coverage of edge cases
- Use proptest for property-based testing where appropriate

### Task 13: Create integration test in `tests/integration/test_ralph_engine.rs`

Test full engine flow:

```rust
#[test]
fn test_ralph_engine_completes_simple_prd() {
    // Create temporary PRD directory
    // Create simple prd.json with 2 stories
    // Start Ralph engine
    // Assert both stories completed
    // Assert progress.txt updated
    // Assert prd.json updated
}

#[test]
fn test_ralph_engine_handles_dependencies() {
    // Create PRD with dependent stories
    // Start Ralph engine
    // Assert execution order respects dependencies
}

#[test]
fn test_ralph_engine_retries_failed_work_orders() {
    // Create PRD with story that fails first attempt
    // Configure retry policy
    // Start Ralph engine
    // Assert retry attempted
    // Assert eventual success or max retries
}
```

- Use tempdir for isolated test environments
- Mock agent execution for deterministic tests
- Test error scenarios

### Task 14: Run linters and type checking

Validate code quality:

```bash
# Lint check
cargo clippy -- -D warnings

# Format check
cargo fmt -- --check

# Type check (implicit in cargo build)
cargo check
```

- Fix all clippy warnings
- Ensure consistent formatting
- Resolve any type errors

### Task 15: Run full test suite

Execute all tests:

```bash
# Unit tests
cargo test --lib

# Integration tests
cargo test --test '*'

# All tests with output
cargo test -- --nocapture

# With coverage (if tarpaulin installed)
cargo tarpaulin --out Html
```

- Ensure all tests pass
- Review coverage report
- Add tests for uncovered code paths

### Task 16: Write architecture documentation

Create `docs/ralph-engine-architecture.md`:

- Overview of Ralph Loop Core Engine
- Architecture diagram showing components
- Data flow through the engine
- State machine diagrams
- Integration points with Shards
- Configuration options
- Example usage scenarios

### Task 17: Write API documentation

Create `docs/ralph-api.md`:

- Public API documentation
- Function signatures with examples
- Error handling guide
- Configuration reference
- CLI command reference
- Code examples for common tasks

### Task 18: Manual testing - Create sample PRD

Create test PRD for manual validation:

```bash
# Create sample PRD
mkdir -p .archon/ralph/test-feature

# Create prd.json
cat > .archon/ralph/test-feature/prd.json << 'EOF'
{
  "project": "TestFeature",
  "branchName": "ralph/test-feature",
  "description": "Test Ralph engine",
  "userStories": [
    {
      "id": "US-001",
      "title": "Add hello function",
      "description": "Create a simple hello world function",
      "acceptanceCriteria": ["Function exists", "cargo check passes"],
      "technicalNotes": "Simple function in src/test_hello.rs",
      "dependsOn": [],
      "priority": 1,
      "passes": false,
      "notes": ""
    }
  ]
}
EOF

# Create prd.md
cat > .archon/ralph/test-feature/prd.md << 'EOF'
# Test Feature PRD
...
EOF

# Create progress.txt
echo "# Progress Log - Test Feature\nStarted: $(date -u +%Y-%m-%dT%H:%M:%SZ)\n---" > .archon/ralph/test-feature/progress.txt
```

### Task 19: Manual testing - Start Ralph engine

Test CLI commands:

```bash
# Start Ralph engine
cargo run -- ralph-start .archon/ralph/test-feature

# In another terminal, check status
cargo run -- ralph-status .archon/ralph/test-feature

# Stop engine if needed
cargo run -- ralph-stop .archon/ralph/test-feature
```

- Verify structured logs output
- Check progress.txt updates
- Verify prd.json updates
- Test error scenarios

### Task 20: Validate zero regressions

Run all validation commands:

```bash
# Lint check
cargo clippy -- -D warnings

# Format check
cargo fmt -- --check

# Type check
cargo check

# All tests
cargo test

# Build release
cargo build --release
```

- Ensure zero warnings
- All tests pass
- Release build succeeds
- No regressions in existing functionality

## Testing Strategy

All testing follows Rust conventions with inline tests and separate integration tests.

### Unit Tests

**Location**: Inline `#[cfg(test)]` modules within source files

**Coverage**:
- `operations.rs`: Test all pure business logic functions
  - `validate_prd`: Test valid PRDs, detect cycles, missing dependencies
  - `find_next_work_order`: Test priority ordering, dependency blocking
  - `calculate_retry_delay`: Test exponential backoff, max cap
  - `transition_work_order_status`: Test valid/invalid state transitions

- `queue.rs`: Test queue management
  - Work order ordering by priority
  - Dependency resolution
  - Status updates

- `retry.rs`: Test retry policies
  - Retry decision logic
  - Delay calculations
  - Error classification

- `errors.rs`: Test error types
  - Error codes match variants
  - User error classification
  - Display messages

**Pattern**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_name_describes_behavior() {
        // Arrange
        let input = setup_test_data();

        // Act
        let result = function_under_test(input);

        // Assert
        assert_eq!(result, expected);
    }
}
```

### Integration Tests

**Location**: `tests/integration/test_ralph_engine.rs`

**Coverage**:
- Full engine lifecycle: start → execute → complete
- Dependency resolution across multiple work orders
- Retry logic with failures
- State persistence and recovery
- Error handling scenarios

**Pattern**:
```rust
#[test]
fn test_integration_scenario() {
    // Use tempdir for isolation
    let temp_dir = tempdir().unwrap();

    // Create test PRD
    setup_test_prd(&temp_dir);

    // Execute engine
    let result = start_ralph_engine(prd_path, config);

    // Verify outcomes
    assert!(result.is_ok());
    assert_progress_updated(&temp_dir);
}
```

### Edge Cases

Must test these critical edge cases:

1. **Empty work order queue** - Engine handles gracefully
2. **All work orders blocked** - Detects deadlock, reports error
3. **Circular dependencies** - Detected during validation
4. **Max iterations reached** - Graceful stop, save state
5. **Work order execution timeout** - Marked as failed, retry logic kicks in
6. **Corrupt prd.json** - Validation error with helpful message
7. **Missing PRD directory** - Clear error message
8. **Process killed mid-execution** - State recovery on restart
9. **Rapid state changes** - Atomic file writes prevent corruption
10. **Retry exhaustion** - Work order marked permanently failed

### Property-Based Testing

Use `proptest` for:
- Retry delay calculations always within bounds
- State transitions never produce invalid states
- Priority ordering is stable and correct

## Acceptance Criteria

The Ralph Loop Core Engine feature is complete when:

1. ✅ **Core module structure exists** - `src/ralph/` with all required files
2. ✅ **Types are well-defined** - `WorkOrder`, `PRD`, `UserStory`, `RalphEngine` with Serde support
3. ✅ **Error handling is comprehensive** - `RalphError` implements `ShardsError` with proper codes
4. ✅ **Queue management works** - Priority queue with dependency resolution
5. ✅ **Retry logic is robust** - Exponential backoff with configurable policies
6. ✅ **State persistence is reliable** - Atomic saves, backward compatible loads
7. ✅ **Work order execution completes** - Integrates with sessions, tracks progress
8. ✅ **CLI commands function** - `ralph-start`, `ralph-status`, `ralph-stop` work correctly
9. ✅ **Structured logging is consistent** - Events follow `ralph.{component}.{action}_{state}` pattern
10. ✅ **Unit tests pass** - All pure business logic covered, tests in source files
11. ✅ **Integration tests pass** - Full engine flow tested end-to-end
12. ✅ **Linting passes** - `cargo clippy` reports zero warnings
13. ✅ **Type checking passes** - `cargo check` succeeds
14. ✅ **Manual testing validates** - Sample PRD executes successfully, progress tracked
15. ✅ **Documentation is complete** - Architecture and API docs written
16. ✅ **Zero regressions** - Existing Shards functionality unaffected

## Validation Commands

Execute every command to validate the feature works correctly with zero regressions.

### Linting and Type Checking

```bash
# Lint check - must pass with zero warnings
cargo clippy -- -D warnings

# Format check - code must be formatted
cargo fmt -- --check

# Type check - must compile without errors
cargo check

# Check all targets (lib, bins, tests)
cargo check --all-targets
```

### Unit Tests

```bash
# Run unit tests (tests in src/ files)
cargo test --lib

# Run with output for debugging
cargo test --lib -- --nocapture

# Run specific module tests
cargo test --lib ralph::operations::tests

# Run with coverage (if tarpaulin installed)
cargo tarpaulin --lib --out Html
```

### Integration Tests

```bash
# Run integration tests
cargo test --test '*'

# Run specific integration test
cargo test --test test_ralph_engine

# Run with output
cargo test --test '*' -- --nocapture
```

### Full Test Suite

```bash
# Run all tests (unit + integration)
cargo test

# Run with verbose output
cargo test -- --nocapture --test-threads=1

# Generate coverage report
cargo tarpaulin --out Html --output-dir coverage
```

### Build Validation

```bash
# Debug build
cargo build

# Release build (optimizations enabled)
cargo build --release

# Check binary size (should be reasonable)
ls -lh target/release/shards
```

### Manual CLI Testing

```bash
# Create test PRD
mkdir -p .archon/ralph/test-simple
echo '{"project":"Test","branchName":"ralph/test","description":"Test","userStories":[{"id":"US-001","title":"Test","description":"Test story","acceptanceCriteria":["Passes"],"technicalNotes":"","dependsOn":[],"priority":1,"passes":false,"notes":""}]}' > .archon/ralph/test-simple/prd.json
echo "# Test PRD\n## Overview\nTest PRD for validation" > .archon/ralph/test-simple/prd.md
echo "# Progress Log\nStarted: $(date -u +%Y-%m-%dT%H:%M:%SZ)\n---" > .archon/ralph/test-simple/progress.txt

# Test Ralph start command
cargo run -- ralph-start .archon/ralph/test-simple

# Test Ralph status command
cargo run -- ralph-status .archon/ralph/test-simple

# Verify outputs
cat .archon/ralph/test-simple/progress.txt
cat .archon/ralph/test-simple/prd.json

# Clean up test
rm -rf .archon/ralph/test-simple
```

### Regression Testing

```bash
# Ensure existing commands still work
cargo run -- create test-shard --agent kiro
cargo run -- list
cargo run -- status test-shard
cargo run -- destroy test-shard

# Verify existing tests pass
cargo test sessions::
cargo test git::
cargo test terminal::
cargo test health::
```

### Performance Validation

```bash
# Benchmark (if criterion installed)
cargo bench

# Profile release build
cargo build --release
time ./target/release/shards ralph-start .archon/ralph/test-simple

# Check binary size hasn't bloated
ls -lh target/release/shards
```

### Documentation Validation

```bash
# Generate documentation
cargo doc --no-deps --open

# Verify all public items documented
cargo doc --no-deps 2>&1 | grep warning

# Check documentation examples compile
cargo test --doc
```

**Required validation commands** (must pass):

1. `cargo clippy -- -D warnings` - Zero linting warnings
2. `cargo fmt -- --check` - Code properly formatted
3. `cargo check --all-targets` - Type checking passes
4. `cargo test` - All tests pass
5. `cargo build --release` - Release build succeeds
6. Manual CLI test with sample PRD - Commands work correctly

**Success criteria**: All validation commands pass with zero errors, zero warnings, and zero regressions.

## Notes

### Design Decisions

1. **Type-state pattern for WorkOrder status** - Prevents invalid state transitions at compile time
2. **Handler/Operations split** - Separates I/O orchestration from pure business logic for testability
3. **Exponential backoff with cap** - Balances retry attempts with system load
4. **Atomic file writes** - Uses tempfile pattern to prevent state corruption
5. **Structured logging** - Enables log aggregation and analysis in production

### Future Considerations

1. **Parallel work order execution** - Execute independent work orders concurrently
2. **Distributed Ralph** - Multiple Ralph engines coordinating via shared state
3. **Web UI for monitoring** - Real-time dashboard showing work order progress
4. **Webhooks for notifications** - Alert on completion, failures, or specific events
5. **Custom validation commands** - Allow PRDs to specify validation beyond defaults
6. **Work order priorities** - Support dynamic priority adjustment
7. **Checkpoint/Resume** - Save detailed execution state for fine-grained recovery

### Dependencies to Add

If needed during implementation:

```bash
# For async task execution (if choosing async approach)
cargo add tokio --features full

# For retry logic (if not implementing custom)
cargo add tokio-retry

# For testing
cargo add --dev proptest
cargo add --dev tempfile
cargo add --dev criterion  # For benchmarks
```

### Integration with Archon Workflows

This core engine will replace/complement the shell script approach in:
- `.archon/workflows/ralph-fresh.yaml`
- `.archon/workflows/ralph-stateful.yaml`
- `scripts/RALPH_LOOP.md`

The Rust implementation provides:
- Better error handling and recovery
- Native integration with Shards sessions
- Type safety and compile-time guarantees
- Superior performance
- Easier testing and maintenance

### Logging Example

All Ralph operations will emit structured events:

```
ralph.engine.start_initiated prd_path=".archon/ralph/feature-x"
ralph.prd.load_completed stories=5
ralph.queue.initialized pending=5
ralph.work_order.execute_started id="US-001" title="Add feature"
ralph.work_order.execute_completed id="US-001" duration_ms=45000
ralph.state.save_completed
ralph.engine.iteration_completed iteration=1 remaining=4
ralph.engine.all_complete total_iterations=5
```

This follows Shards' established event naming pattern and enables powerful log analysis.
