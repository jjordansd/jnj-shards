/// Build execution monitoring system for tracking build processes.
///
/// This module provides comprehensive monitoring of build processes running within
/// Shards sessions. It tracks build progress through stages (initialization, compilation,
/// testing, packaging), collects performance metrics (CPU, memory, duration), detects
/// failures with detailed error context, and maintains a historical database.
///
/// # Architecture
///
/// The build monitoring system uses an **observer pattern** where build monitors attach to
/// running processes and stream their output through framework-specific parsers. This
/// preserves the non-invasive monitoring approach used throughout Shards.
///
/// # Example Usage
///
/// ```rust,no_run
/// use shards::builds::{handler, BuildId};
/// use shards::core::config::Config;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let config = Config::load()?;
///
/// // Start monitoring a build
/// let build_id = handler::start_build_monitoring(
///     "session-123",
///     "cargo build --release",
///     12345, // process PID
///     &config
/// )?;
///
/// // Query build status
/// let build = handler::get_build_status(build_id)?;
/// println!("Build status: {:?}", build.status);
///
/// // List recent builds
/// let builds = handler::list_builds(Some("session-123"), 10)?;
/// # Ok(())
/// # }
/// ```

pub mod errors;
pub mod handler;
pub mod monitor;
pub mod operations;
pub mod parser;
pub mod storage;
pub mod types;

// Re-export commonly used types
pub use errors::BuildError;
pub use types::{
    BuildErrorContext, BuildExecution, BuildId, BuildMetrics, BuildOutcome, BuildStage,
    BuildStageTransition, BuildStatus, MetricsSample,
};
