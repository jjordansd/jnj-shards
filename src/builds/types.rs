use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

/// Unique identifier for a build execution.
///
/// A `BuildId` is a wrapper around a UUID v4 that uniquely identifies a build
/// execution within the Shards system. Build IDs are used to correlate events,
/// query build status, and manage the build lifecycle.
///
/// # Example
///
/// ```
/// use shards::builds::BuildId;
///
/// let build_id = BuildId::new();
/// println!("Build ID: {}", build_id);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BuildId(Uuid);

impl BuildId {
    /// Creates a new random build ID using UUID v4.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Returns the underlying UUID.
    pub fn uuid(&self) -> Uuid {
        self.0
    }
}

impl Default for BuildId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for BuildId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for BuildId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

/// Stage of a build execution.
///
/// Represents the current phase of a build process, from initialization through
/// completion or failure. Stages are detected by parsing build tool output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildStage {
    /// Build is being initialized (pre-compilation setup).
    Initializing,
    /// Resolving and downloading dependencies.
    ResolvingDependencies,
    /// Compiling source code.
    Compiling,
    /// Running tests.
    Testing,
    /// Packaging artifacts (creating binaries, archives, etc.).
    Packaging,
    /// Build completed successfully.
    Completed,
    /// Build failed at some stage.
    Failed,
}

impl fmt::Display for BuildStage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Initializing => write!(f, "Initializing"),
            Self::ResolvingDependencies => write!(f, "Resolving Dependencies"),
            Self::Compiling => write!(f, "Compiling"),
            Self::Testing => write!(f, "Testing"),
            Self::Packaging => write!(f, "Packaging"),
            Self::Completed => write!(f, "Completed"),
            Self::Failed => write!(f, "Failed"),
        }
    }
}

/// Overall status of a build execution.
///
/// Represents the high-level state of a build, distinct from the current stage.
/// A build can be Running and in the Compiling stage, or Failed after a TestFailure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildStatus {
    /// Build is currently executing.
    Running,
    /// Build completed successfully.
    Succeeded,
    /// Build failed.
    Failed,
    /// Build timed out.
    Timeout,
    /// Build was cancelled by user or system.
    Cancelled,
}

impl fmt::Display for BuildStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Running => write!(f, "Running"),
            Self::Succeeded => write!(f, "Succeeded"),
            Self::Failed => write!(f, "Failed"),
            Self::Timeout => write!(f, "Timeout"),
            Self::Cancelled => write!(f, "Cancelled"),
        }
    }
}

/// Outcome categorization for completed builds.
///
/// Provides detailed categorization of why a build succeeded or failed,
/// enabling better analytics and debugging.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildOutcome {
    /// Build succeeded.
    Success,
    /// Build failed due to compilation errors.
    CompilationError,
    /// Build failed due to test failures.
    TestFailure,
    /// Build timed out.
    Timeout,
    /// Build failed due to resource exhaustion (OOM, disk full, etc.).
    ResourceExhaustion,
    /// Build failed due to dependency resolution errors.
    DependencyError,
    /// Build failed for unknown or uncategorized reasons.
    UnknownFailure,
}

impl fmt::Display for BuildOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Success => write!(f, "Success"),
            Self::CompilationError => write!(f, "Compilation Error"),
            Self::TestFailure => write!(f, "Test Failure"),
            Self::Timeout => write!(f, "Timeout"),
            Self::ResourceExhaustion => write!(f, "Resource Exhaustion"),
            Self::DependencyError => write!(f, "Dependency Error"),
            Self::UnknownFailure => write!(f, "Unknown Failure"),
        }
    }
}

/// A single metrics sample collected during build execution.
///
/// Contains point-in-time measurements of CPU and memory usage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsSample {
    /// Timestamp when the sample was taken.
    pub timestamp: DateTime<Utc>,
    /// CPU usage percentage (0.0 - 100.0).
    pub cpu_percent: f32,
    /// Memory usage in bytes.
    pub memory_bytes: u64,
}

/// Aggregated metrics for a build execution.
///
/// Contains both raw samples and calculated statistics (peak, average)
/// for CPU and memory usage throughout the build.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildMetrics {
    /// Individual CPU/memory samples collected during build.
    pub samples: Vec<MetricsSample>,
    /// Peak CPU usage percentage observed.
    pub peak_cpu: f32,
    /// Peak memory usage in bytes observed.
    pub peak_memory: u64,
    /// Average CPU usage percentage.
    pub average_cpu: f32,
    /// Average memory usage in bytes.
    pub average_memory: u64,
}

impl BuildMetrics {
    /// Creates empty build metrics.
    pub fn empty() -> Self {
        Self {
            samples: Vec::new(),
            peak_cpu: 0.0,
            peak_memory: 0,
            average_cpu: 0.0,
            average_memory: 0,
        }
    }

    /// Creates metrics from samples and calculates statistics.
    pub fn from_samples(samples: Vec<MetricsSample>) -> Self {
        if samples.is_empty() {
            return Self::empty();
        }

        let peak_cpu = samples
            .iter()
            .map(|s| s.cpu_percent)
            .fold(0.0f32, f32::max);

        let peak_memory = samples.iter().map(|s| s.memory_bytes).max().unwrap_or(0);

        let average_cpu = samples.iter().map(|s| s.cpu_percent).sum::<f32>() / samples.len() as f32;

        let average_memory =
            samples.iter().map(|s| s.memory_bytes).sum::<u64>() / samples.len() as u64;

        Self {
            samples,
            peak_cpu,
            peak_memory,
            average_cpu,
            average_memory,
        }
    }
}

/// A stage transition within a build execution.
///
/// Records when a build transitioned to a new stage and how long it spent there.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildStageTransition {
    /// The stage that was entered.
    pub stage: BuildStage,
    /// Timestamp when this stage was entered.
    pub entered_at: DateTime<Utc>,
    /// Duration spent in this stage (None if still in this stage).
    pub duration_ms: Option<u64>,
}

/// Error context captured from build output.
///
/// Provides structured information about build failures, extracted from
/// build tool output (compiler errors, test failures, etc.).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildErrorContext {
    /// Type of error (e.g., "compilation_error", "test_failure").
    pub error_type: String,
    /// Source file path where the error occurred (if available).
    pub file_path: Option<String>,
    /// Line number where the error occurred (if available).
    pub line_number: Option<u32>,
    /// Error message from the build tool.
    pub error_message: String,
    /// Snippet of log output around the error (for context).
    pub log_snippet: String,
}

/// Complete record of a build execution.
///
/// Tracks the full lifecycle of a build from start to completion,
/// including all stage transitions, metrics, and error context.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildExecution {
    /// Unique identifier for this build.
    pub id: BuildId,
    /// Session ID that executed this build.
    pub session_id: String,
    /// Build command that was executed.
    pub command: String,
    /// Timestamp when the build started.
    pub started_at: DateTime<Utc>,
    /// Timestamp when the build completed (None if still running).
    pub completed_at: Option<DateTime<Utc>>,
    /// Total build duration in milliseconds (None if still running).
    pub duration_ms: Option<u64>,
    /// Stage transitions throughout the build.
    pub stages: Vec<BuildStageTransition>,
    /// Current stage (last stage in transitions).
    pub current_stage: BuildStage,
    /// Overall build status.
    pub status: BuildStatus,
    /// Build outcome (populated on completion).
    pub outcome: Option<BuildOutcome>,
    /// Performance metrics collected during build.
    pub metrics: BuildMetrics,
    /// Error context (populated on failure).
    pub error_context: Option<BuildErrorContext>,
}

impl BuildExecution {
    /// Creates a new build execution record in Running state.
    pub fn new(id: BuildId, session_id: String, command: String) -> Self {
        let now = Utc::now();
        Self {
            id,
            session_id,
            command,
            started_at: now,
            completed_at: None,
            duration_ms: None,
            stages: vec![BuildStageTransition {
                stage: BuildStage::Initializing,
                entered_at: now,
                duration_ms: None,
            }],
            current_stage: BuildStage::Initializing,
            status: BuildStatus::Running,
            outcome: None,
            metrics: BuildMetrics::empty(),
            error_context: None,
        }
    }

    /// Returns the current stage (last stage in the transitions list).
    pub fn get_current_stage(&self) -> BuildStage {
        self.stages
            .last()
            .map(|t| t.stage)
            .unwrap_or(BuildStage::Initializing)
    }

    /// Transitions to a new stage.
    pub fn transition_to_stage(&mut self, stage: BuildStage) {
        let now = Utc::now();

        // Finalize duration of previous stage
        if let Some(last_transition) = self.stages.last_mut() {
            if last_transition.duration_ms.is_none() {
                let duration = (now - last_transition.entered_at).num_milliseconds() as u64;
                last_transition.duration_ms = Some(duration);
            }
        }

        // Add new stage transition
        self.stages.push(BuildStageTransition {
            stage,
            entered_at: now,
            duration_ms: None,
        });

        self.current_stage = stage;
    }

    /// Marks the build as completed with the given status and outcome.
    pub fn complete(&mut self, status: BuildStatus, outcome: BuildOutcome) {
        let now = Utc::now();
        self.completed_at = Some(now);
        self.duration_ms = Some((now - self.started_at).num_milliseconds() as u64);
        self.status = status;
        self.outcome = Some(outcome);

        // Finalize duration of last stage
        if let Some(last_transition) = self.stages.last_mut() {
            if last_transition.duration_ms.is_none() {
                let duration = (now - last_transition.entered_at).num_milliseconds() as u64;
                last_transition.duration_ms = Some(duration);
            }
        }

        // Transition to appropriate final stage
        match status {
            BuildStatus::Succeeded => {
                if self.current_stage != BuildStage::Completed {
                    self.transition_to_stage(BuildStage::Completed);
                }
            }
            BuildStatus::Failed | BuildStatus::Timeout | BuildStatus::Cancelled => {
                if self.current_stage != BuildStage::Failed {
                    self.transition_to_stage(BuildStage::Failed);
                }
            }
            BuildStatus::Running => {} // Should not happen
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_id_generation() {
        let id1 = BuildId::new();
        let id2 = BuildId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_build_id_display() {
        let id = BuildId::new();
        let display = format!("{}", id);
        assert!(display.len() > 0);
    }

    #[test]
    fn test_build_id_from_str() {
        let uuid_str = "550e8400-e29b-41d4-a716-446655440000";
        let id: BuildId = uuid_str.parse().unwrap();
        assert_eq!(id.to_string(), uuid_str);
    }

    #[test]
    fn test_build_id_serialization() {
        let id = BuildId::new();
        let json = serde_json::to_string(&id).unwrap();
        let deserialized: BuildId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, deserialized);
    }

    #[test]
    fn test_build_stage_display() {
        assert_eq!(BuildStage::Compiling.to_string(), "Compiling");
        assert_eq!(BuildStage::Testing.to_string(), "Testing");
        assert_eq!(BuildStage::Failed.to_string(), "Failed");
    }

    #[test]
    fn test_build_status_display() {
        assert_eq!(BuildStatus::Running.to_string(), "Running");
        assert_eq!(BuildStatus::Succeeded.to_string(), "Succeeded");
        assert_eq!(BuildStatus::Failed.to_string(), "Failed");
    }

    #[test]
    fn test_build_outcome_display() {
        assert_eq!(BuildOutcome::Success.to_string(), "Success");
        assert_eq!(
            BuildOutcome::CompilationError.to_string(),
            "Compilation Error"
        );
        assert_eq!(BuildOutcome::TestFailure.to_string(), "Test Failure");
    }

    #[test]
    fn test_metrics_sample_creation() {
        let sample = MetricsSample {
            timestamp: Utc::now(),
            cpu_percent: 45.5,
            memory_bytes: 1024 * 1024 * 100, // 100MB
        };
        assert_eq!(sample.cpu_percent, 45.5);
        assert_eq!(sample.memory_bytes, 104_857_600);
    }

    #[test]
    fn test_build_metrics_empty() {
        let metrics = BuildMetrics::empty();
        assert_eq!(metrics.samples.len(), 0);
        assert_eq!(metrics.peak_cpu, 0.0);
        assert_eq!(metrics.peak_memory, 0);
    }

    #[test]
    fn test_build_metrics_from_samples() {
        let samples = vec![
            MetricsSample {
                timestamp: Utc::now(),
                cpu_percent: 10.0,
                memory_bytes: 100,
            },
            MetricsSample {
                timestamp: Utc::now(),
                cpu_percent: 50.0,
                memory_bytes: 500,
            },
            MetricsSample {
                timestamp: Utc::now(),
                cpu_percent: 30.0,
                memory_bytes: 300,
            },
        ];

        let metrics = BuildMetrics::from_samples(samples);
        assert_eq!(metrics.peak_cpu, 50.0);
        assert_eq!(metrics.peak_memory, 500);
        assert_eq!(metrics.average_cpu, 30.0);
        assert_eq!(metrics.average_memory, 300);
        assert_eq!(metrics.samples.len(), 3);
    }

    #[test]
    fn test_build_execution_new() {
        let id = BuildId::new();
        let build = BuildExecution::new(id, "session-123".to_string(), "cargo build".to_string());

        assert_eq!(build.id, id);
        assert_eq!(build.session_id, "session-123");
        assert_eq!(build.command, "cargo build");
        assert_eq!(build.status, BuildStatus::Running);
        assert_eq!(build.current_stage, BuildStage::Initializing);
        assert_eq!(build.stages.len(), 1);
        assert!(build.completed_at.is_none());
        assert!(build.outcome.is_none());
    }

    #[test]
    fn test_build_execution_stage_transition() {
        let id = BuildId::new();
        let mut build =
            BuildExecution::new(id, "session-123".to_string(), "cargo build".to_string());

        build.transition_to_stage(BuildStage::Compiling);
        assert_eq!(build.current_stage, BuildStage::Compiling);
        assert_eq!(build.stages.len(), 2);
        assert!(build.stages[0].duration_ms.is_some());

        build.transition_to_stage(BuildStage::Testing);
        assert_eq!(build.current_stage, BuildStage::Testing);
        assert_eq!(build.stages.len(), 3);
        assert!(build.stages[1].duration_ms.is_some());
    }

    #[test]
    fn test_build_execution_complete_success() {
        let id = BuildId::new();
        let mut build =
            BuildExecution::new(id, "session-123".to_string(), "cargo build".to_string());

        build.transition_to_stage(BuildStage::Compiling);
        build.complete(BuildStatus::Succeeded, BuildOutcome::Success);

        assert_eq!(build.status, BuildStatus::Succeeded);
        assert_eq!(build.outcome, Some(BuildOutcome::Success));
        assert!(build.completed_at.is_some());
        assert!(build.duration_ms.is_some());
        assert_eq!(build.current_stage, BuildStage::Completed);
    }

    #[test]
    fn test_build_execution_complete_failure() {
        let id = BuildId::new();
        let mut build =
            BuildExecution::new(id, "session-123".to_string(), "cargo build".to_string());

        build.transition_to_stage(BuildStage::Compiling);
        build.complete(BuildStatus::Failed, BuildOutcome::CompilationError);

        assert_eq!(build.status, BuildStatus::Failed);
        assert_eq!(build.outcome, Some(BuildOutcome::CompilationError));
        assert!(build.completed_at.is_some());
        assert!(build.duration_ms.is_some());
        assert_eq!(build.current_stage, BuildStage::Failed);
    }

    #[test]
    fn test_build_execution_serialization() {
        let id = BuildId::new();
        let build = BuildExecution::new(id, "session-123".to_string(), "cargo build".to_string());

        let json = serde_json::to_string(&build).unwrap();
        let deserialized: BuildExecution = serde_json::from_str(&json).unwrap();

        assert_eq!(build.id, deserialized.id);
        assert_eq!(build.session_id, deserialized.session_id);
        assert_eq!(build.command, deserialized.command);
        assert_eq!(build.status, deserialized.status);
    }

    #[test]
    fn test_build_error_context() {
        let context = BuildErrorContext {
            error_type: "compilation_error".to_string(),
            file_path: Some("src/main.rs".to_string()),
            line_number: Some(42),
            error_message: "expected `;`".to_string(),
            log_snippet: "error: expected `;`\n  --> src/main.rs:42:10".to_string(),
        };

        assert_eq!(context.error_type, "compilation_error");
        assert_eq!(context.file_path, Some("src/main.rs".to_string()));
        assert_eq!(context.line_number, Some(42));
    }
}
