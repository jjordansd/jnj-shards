# Ralph Loop Core Engine - API Documentation

## Public API

### Handler Functions

#### `start_ralph_engine`

Start the Ralph Loop engine to process PRD work orders.

```rust
pub fn start_ralph_engine(
    prd_path: PathBuf,
    config: RalphConfig
) -> ShardsResult<()>
```

**Parameters:**
- `prd_path`: Path to PRD directory containing `prd.json`
- `config`: Ralph configuration (max iterations, retry policy, etc.)

**Returns:**
- `Ok(())`: All work orders completed successfully
- `Err`: PRD not found, validation failed, max iterations reached, or all work orders blocked

**Example:**
```rust
use shards::ralph::{start_ralph_engine, RalphConfig};
use std::path::PathBuf;

let prd_path = PathBuf::from(".archon/ralph/my-feature");
let config = RalphConfig::default();

match start_ralph_engine(prd_path, config) {
    Ok(()) => println!("All work orders completed!"),
    Err(e) => eprintln!("Engine failed: {}", e),
}
```

#### `get_ralph_status`

Get current status of Ralph engine.

```rust
pub fn get_ralph_status(prd_path: PathBuf) -> ShardsResult<EngineStatus>
```

**Returns:**
- Engine ID, current iteration, max iterations
- Queue statistics (pending, executing, completed, failed counts)
- Start timestamp

**Example:**
```rust
use shards::ralph::get_ralph_status;

let status = get_ralph_status(prd_path)?;
println!("Iteration: {}/{}", status.iteration, status.max_iterations);
println!("Completed: {}/{}", status.stats.completed, status.stats.total);
```

#### `stop_ralph_engine`

Stop Ralph engine gracefully.

```rust
pub fn stop_ralph_engine(prd_path: PathBuf) -> ShardsResult<()>
```

**Note:** Currently a stub - full implementation pending.

---

## Core Types

### `RalphConfig`

Configuration for Ralph Loop engine.

```rust
pub struct RalphConfig {
    pub max_iterations: u32,             // Default: 20
    pub retry_max_attempts: u32,         // Default: 3
    pub retry_base_delay_ms: u64,        // Default: 1000
    pub retry_max_delay_ms: u64,         // Default: 8000
    pub work_order_timeout_secs: u64,    // Default: 300
}
```

**Example:**
```rust
let config = RalphConfig {
    max_iterations: 30,
    retry_max_attempts: 5,
    retry_base_delay_ms: 2000,
    retry_max_delay_ms: 16000,
    work_order_timeout_secs: 600,
};
```

### `WorkOrder`

Represents a PRD user story as a work order.

```rust
pub struct WorkOrder {
    pub id: String,
    pub prd_path: PathBuf,
    pub title: String,
    pub description: String,
    pub acceptance_criteria: Vec<String>,
    pub depends_on: Vec<String>,
    pub priority: u32,
    pub status: WorkOrderStatus,
    pub created_at: String,
    pub notes: String,
}
```

### `WorkOrderStatus`

State machine for work order status.

```rust
pub enum WorkOrderStatus {
    Pending,
    Executing { started_at: String, attempt: u32 },
    Completed { completed_at: String },
    Failed { failed_at: String, error: String, retry_count: u32 },
}
```

### `PRD`

Product Requirements Document structure.

```rust
pub struct PRD {
    pub project: String,
    pub branch_name: String,
    pub description: String,
    pub user_stories: Vec<UserStory>,
}
```

Matches `prd.json` format with camelCase field names.

### `EngineStatus`

Current status of Ralph engine.

```rust
pub struct EngineStatus {
    pub id: String,
    pub iteration: u32,
    pub max_iterations: u32,
    pub stats: QueueStats,
    pub started_at: String,
}
```

### `QueueStats`

Statistics about work order queue.

```rust
pub struct QueueStats {
    pub total: usize,
    pub pending: usize,
    pub executing: usize,
    pub completed: usize,
    pub failed: usize,
}
```

---

## Error Handling

### `RalphError`

Ralph-specific errors implementing `ShardsError` trait.

```rust
pub enum RalphError {
    PrdNotFound { path: String },
    InvalidPrd { message: String },
    WorkOrderNotFound { id: String },
    DependencyCycle { cycle: String },
    MaxIterationsReached { max: u32 },
    ExecutionFailed { message: String },
    AllWorkOrdersBlocked,
    StatePersistenceFailed { message: String },
    IoError { source: std::io::Error },
    JsonError { source: serde_json::Error },
}
```

**Error Codes:**
- `RALPH_PRD_NOT_FOUND`
- `RALPH_INVALID_PRD`
- `RALPH_WORK_ORDER_NOT_FOUND`
- `RALPH_DEPENDENCY_CYCLE`
- `RALPH_MAX_ITERATIONS`
- `RALPH_EXECUTION_FAILED`
- `RALPH_ALL_BLOCKED`
- `RALPH_STATE_FAILED`

**Example:**
```rust
use shards::ralph::{start_ralph_engine, RalphError};

match start_ralph_engine(prd_path, config) {
    Err(e) => {
        if let Some(ralph_err) = e.downcast_ref::<RalphError>() {
            match ralph_err {
                RalphError::PrdNotFound { path } => {
                    eprintln!("PRD not found: {}", path);
                }
                RalphError::DependencyCycle { cycle } => {
                    eprintln!("Circular dependencies: {}", cycle);
                }
                _ => eprintln!("Error: {}", ralph_err),
            }
        }
    }
    Ok(()) => println!("Success!"),
}
```

---

## Operations (Pure Logic)

Pure functions for business logic (useful for custom integrations).

### `validate_prd`

```rust
pub fn validate_prd(prd: &PRD) -> Result<(), RalphError>
```

Validates PRD structure:
- No duplicate story IDs
- All dependencies reference existing stories
- No circular dependencies

### `find_next_work_order`

```rust
pub fn find_next_work_order(work_orders: &[WorkOrder]) -> Option<&WorkOrder>
```

Returns the next work order to execute (highest priority with all dependencies met).

### `calculate_retry_delay`

```rust
pub fn calculate_retry_delay(
    attempt: u32,
    base_delay_ms: u64,
    max_delay_ms: u64
) -> u64
```

Calculates exponential backoff delay: `base_delay * 2^attempt`, capped at `max_delay`.

---

## CLI Commands

### Start Ralph Engine

```bash
shards ralph-start <prd-path> [--max-iterations <n>]
```

**Example:**
```bash
shards ralph-start .archon/ralph/my-feature --max-iterations 30
```

### Get Status

```bash
shards ralph-status <prd-path>
```

**Example:**
```bash
shards ralph-status .archon/ralph/my-feature
```

### Stop Engine

```bash
shards ralph-stop <prd-path>
```

---

## PRD Format

Ralph expects a `prd.json` file with this structure:

```json
{
  "project": "My Project",
  "branchName": "feature/my-feature",
  "description": "Description of the feature",
  "userStories": [
    {
      "id": "US-001",
      "title": "Implement core functionality",
      "description": "Detailed description",
      "acceptanceCriteria": [
        "Criterion 1",
        "Criterion 2"
      ],
      "technicalNotes": "Technical details",
      "dependsOn": [],
      "priority": 1,
      "passes": false,
      "notes": ""
    }
  ]
}
```

**Fields:**
- `id`: Unique story identifier (e.g., "US-001")
- `title`: Short title
- `description`: Detailed description
- `acceptanceCriteria`: List of criteria that must be met
- `technicalNotes`: Technical implementation notes
- `dependsOn`: List of story IDs this story depends on
- `priority`: Priority (lower number = higher priority)
- `passes`: Whether all acceptance criteria pass (updated by engine)
- `notes`: Additional notes (updated by engine)

---

## State Persistence

Ralph saves engine state to `ralph-state.json` in the PRD directory:

```json
{
  "id": "ralph-1234567890",
  "prd_path": "/path/to/prd",
  "work_orders": [...],
  "current_iteration": 5,
  "max_iterations": 20,
  "started_at": "2024-01-01T00:00:00Z",
  "config": {...}
}
```

This allows resuming after interruption or failure.

---

## Logging Events

Ralph emits structured logs for monitoring:

- `ralph.engine.start_initiated`
- `ralph.prd.load_completed`
- `ralph.queue.initialized`
- `ralph.work_order.execute_started`
- `ralph.work_order.execute_completed`
- `ralph.work_order.retry_exhausted`
- `ralph.state.save_completed`
- `ralph.engine.iteration_completed`
- `ralph.engine.all_complete`

Use with structured logging tools for analysis and alerting.
