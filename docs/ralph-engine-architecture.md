# Ralph Loop Core Engine - Architecture

## Overview

The Ralph Loop Core Engine is an autonomous work order processing system that continuously monitors and executes PRD (Product Requirements Document) user stories with proper error handling, state management, and comprehensive logging.

## Architecture

The engine follows Shards' vertical slice architecture with clear separation of concerns:

```
src/ralph/
├── mod.rs          # Public API exports
├── types.rs        # Core data structures (WorkOrder, PRD, RalphEngine, etc.)
├── errors.rs       # Ralph-specific errors implementing ShardsError trait
├── operations.rs   # Pure business logic (no I/O, fully testable)
├── queue.rs        # Work order queue with priority and dependency handling
├── retry.rs        # Retry logic with exponential backoff
├── state.rs        # State persistence with atomic file writes
├── execution.rs    # Work order execution coordination
└── handler.rs      # Orchestration layer (I/O, coordination)
```

## Component Responsibilities

### Types (`types.rs`)
- **WorkOrder**: Represents a PRD user story with status, dependencies, and metadata
- **WorkOrderStatus**: Enum state machine (Pending → Executing → Completed/Failed)
- **PRD**: Product Requirements Document structure matching prd.json format
- **RalphEngine**: Engine state including work orders, iteration count, configuration
- **RalphConfig**: Configuration for max iterations, retry policies, timeouts

### Errors (`errors.rs`)
- Implements `ShardsError` trait for consistent error handling
- Error codes for programmatic handling (RALPH_PRD_NOT_FOUND, etc.)
- User error classification for appropriate logging levels
- Integration with thiserror for ergonomic error definitions

### Operations (`operations.rs`)
- **Pure business logic** - no I/O, fully testable
- `validate_prd`: Check for duplicate IDs, missing dependencies, circular dependencies
- `find_next_work_order`: Return highest priority work order with dependencies met
- `all_work_orders_complete`: Check if all work orders are done
- `calculate_retry_delay`: Exponential backoff calculation
- `transition_work_order_status`: Type-safe state transitions

### Queue (`queue.rs`)
- Priority queue implementation
- Dependency resolution
- Work order lookup and status updates
- Queue statistics (pending, executing, completed, failed counts)

### Retry (`retry.rs`)
- `RetryPolicy`: Configurable retry behavior
- Exponential backoff with max delay cap
- Error classification (retryable vs. permanent)
- Integration with RalphConfig

### State (`state.rs`)
- Atomic file writes using temp files
- JSON serialization for engine state
- PRD JSON updates when work orders complete
- Progress logging to progress.txt

### Execution (`execution.rs`)
- **Stub implementation** - ready for terminal/session integration
- Execute work orders via agent spawning
- Validate acceptance criteria
- Capture execution results and learnings

### Handler (`handler.rs`)
- Main orchestration loop
- Load PRD and validate structure
- Create/restore engine state
- Execute work orders with retry logic
- Save state after each iteration
- Handle completion and error scenarios

## State Machine

Work orders follow a strict state machine:

```
Pending ──Start──> Executing ──Complete──> Completed
                       │
                       └──Fail──> Failed ──Start──> Executing (retry)
```

State transitions are type-safe and handled by `transition_work_order_status`.

## Dependency Resolution

The engine uses topological sorting to:
1. Detect circular dependencies during PRD validation
2. Ensure work orders execute in correct order
3. Block work orders until dependencies are completed
4. Detect deadlock situations (all work orders blocked)

## Retry Logic

Failed work orders are retried with exponential backoff:
- Base delay: 1000ms
- Formula: `delay = base_delay * 2^attempt`
- Max delay cap: 8000ms
- Max attempts: 3 (configurable)

Errors are classified as retryable (timeouts, network) or permanent (validation, configuration).

## Logging

All operations emit structured logs following Shards conventions:

```
ralph.engine.start_initiated prd_path="/path/to/prd"
ralph.prd.load_completed stories=5
ralph.queue.initialized pending=5
ralph.work_order.execute_started id="US-001" title="Add feature"
ralph.work_order.execute_completed id="US-001" duration_ms=45000
ralph.state.save_completed engine_id="ralph-1234567890" iteration=1
ralph.engine.iteration_completed iteration=1 remaining=4
ralph.engine.all_complete total_iterations=5
```

## Integration Points

### With Existing Shards Components

- **Session Management**: Creates sessions for work order execution
- **Terminal Handler**: Spawns agents to execute work orders
- **Process Tracking**: Monitors agent processes
- **Health Monitoring**: Reports Ralph engine metrics
- **Git Operations**: Validates PRD directories in worktrees

### Future Enhancements

1. **Parallel Execution**: Execute independent work orders concurrently
2. **Distributed Ralph**: Multiple engines coordinating via shared state
3. **Web UI**: Real-time dashboard for monitoring progress
4. **Webhooks**: Notifications for completion, failures, events
5. **Custom Validation**: PRD-specific validation commands

## Configuration

Ralph configuration is part of ShardsConfig:

```toml
[ralph]
max_iterations = 20
retry_max_attempts = 3
retry_base_delay_ms = 1000
retry_max_delay_ms = 8000
work_order_timeout_secs = 300
```

## Testing Strategy

- **Unit Tests**: Inline `#[cfg(test)]` modules for pure logic
- **Integration Tests**: End-to-end engine flows in `tests/integration/`
- **Property-Based Tests**: Using proptest for invariants
- **Test Coverage**: Focus on edge cases (cycles, deadlock, retries)

## Design Decisions

1. **Type-State Pattern**: Prevents invalid state transitions at compile time
2. **Handler/Operations Split**: Separates I/O from business logic for testability
3. **Exponential Backoff with Cap**: Balances retry attempts with system load
4. **Atomic File Writes**: Uses tempfile pattern to prevent state corruption
5. **Structured Logging**: Enables log aggregation and analysis in production
