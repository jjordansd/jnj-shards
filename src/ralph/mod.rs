/// Ralph Loop Core Engine - Autonomous work order processing system
///
/// This module provides the core functionality for the Ralph Loop system,
/// which autonomously processes PRD (Product Requirements Document) user stories
/// with proper error handling, state management, and comprehensive logging.
///
/// # Architecture
///
/// The module follows Shards' vertical slice architecture with clear separation:
/// - `handler`: Orchestration layer (I/O, coordination)
/// - `operations`: Pure business logic (testable, no I/O)
/// - `types`: Core data structures
/// - `errors`: Error types implementing ShardsError
/// - `queue`: Work order queue management
/// - `retry`: Retry logic with exponential backoff
/// - `state`: State persistence
/// - `execution`: Work order execution coordination

pub mod errors;
pub mod handler;
pub mod operations;
pub mod types;
pub mod queue;
pub mod retry;
pub mod state;
pub mod execution;

pub use errors::RalphError;
pub use handler::{start_ralph_engine, get_ralph_status, stop_ralph_engine};
pub use types::{WorkOrder, WorkOrderStatus, PRD, UserStory, RalphEngine, RalphConfig};
