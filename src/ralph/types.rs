use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;

/// Configuration for the Ralph Loop engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RalphConfig {
    /// Maximum number of iterations before stopping
    pub max_iterations: u32,
    /// Maximum number of retry attempts for failed work orders
    pub retry_max_attempts: u32,
    /// Base delay in milliseconds for exponential backoff
    pub retry_base_delay_ms: u64,
    /// Maximum delay in milliseconds for exponential backoff
    pub retry_max_delay_ms: u64,
    /// Timeout in seconds for work order execution
    pub work_order_timeout_secs: u64,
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

/// Status of a work order using enum-based state machine
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WorkOrderStatus {
    /// Work order is pending execution
    Pending,
    /// Work order is currently being executed
    Executing {
        /// When execution started (RFC3339 format)
        started_at: String,
        /// Current attempt number (1-indexed)
        attempt: u32,
    },
    /// Work order completed successfully
    Completed {
        /// When execution completed (RFC3339 format)
        completed_at: String,
    },
    /// Work order execution failed
    Failed {
        /// When execution failed (RFC3339 format)
        failed_at: String,
        /// Error message
        error: String,
        /// Number of retries attempted
        retry_count: u32,
    },
}

impl fmt::Display for WorkOrderStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkOrderStatus::Pending => write!(f, "Pending"),
            WorkOrderStatus::Executing { attempt, .. } => write!(f, "Executing (attempt {})", attempt),
            WorkOrderStatus::Completed { .. } => write!(f, "Completed"),
            WorkOrderStatus::Failed { retry_count, .. } => write!(f, "Failed ({} retries)", retry_count),
        }
    }
}

/// Events that trigger work order state transitions
#[derive(Debug, Clone)]
pub enum WorkOrderEvent {
    /// Start execution
    Start { attempt: u32 },
    /// Mark as completed
    Complete,
    /// Mark as failed
    Fail { error: String, retry_count: u32 },
}

/// Work order representing a PRD user story
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkOrder {
    /// Story ID (e.g., "US-001")
    pub id: String,
    /// Path to PRD directory
    pub prd_path: PathBuf,
    /// Story title
    pub title: String,
    /// Story description
    pub description: String,
    /// Acceptance criteria
    pub acceptance_criteria: Vec<String>,
    /// IDs of stories this depends on
    pub depends_on: Vec<String>,
    /// Priority (lower number = higher priority)
    pub priority: u32,
    /// Current status
    pub status: WorkOrderStatus,
    /// When the work order was created (RFC3339 format)
    pub created_at: String,
    /// Additional notes or technical information
    pub notes: String,
}

impl WorkOrder {
    /// Create a new work order from a user story
    pub fn from_user_story(story: UserStory, prd_path: &PathBuf) -> Self {
        Self {
            id: story.id,
            prd_path: prd_path.clone(),
            title: story.title,
            description: story.description,
            acceptance_criteria: story.acceptance_criteria,
            depends_on: story.depends_on,
            priority: story.priority,
            status: WorkOrderStatus::Pending,
            created_at: chrono::Utc::now().to_rfc3339(),
            notes: story.technical_notes,
        }
    }
}

/// User story from a PRD (maps to prd.json format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserStory {
    /// Story ID
    pub id: String,
    /// Story title
    pub title: String,
    /// Story description
    pub description: String,
    /// Acceptance criteria
    #[serde(rename = "acceptanceCriteria")]
    pub acceptance_criteria: Vec<String>,
    /// Technical notes
    #[serde(rename = "technicalNotes")]
    pub technical_notes: String,
    /// IDs of stories this depends on
    #[serde(rename = "dependsOn")]
    pub depends_on: Vec<String>,
    /// Priority (lower number = higher priority)
    pub priority: u32,
    /// Whether all acceptance criteria pass
    pub passes: bool,
    /// Additional notes
    pub notes: String,
}

/// Product Requirements Document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PRD {
    /// Project name
    pub project: String,
    /// Branch name for this PRD
    #[serde(rename = "branchName")]
    pub branch_name: String,
    /// PRD description
    pub description: String,
    /// List of user stories
    #[serde(rename = "userStories")]
    pub user_stories: Vec<UserStory>,
}

/// Ralph Loop engine state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RalphEngine {
    /// Unique engine ID
    pub id: String,
    /// Path to PRD directory
    pub prd_path: PathBuf,
    /// All work orders
    pub work_orders: Vec<WorkOrder>,
    /// Current iteration number
    pub current_iteration: u32,
    /// Maximum iterations allowed
    pub max_iterations: u32,
    /// When the engine started (RFC3339 format)
    pub started_at: String,
    /// Engine configuration
    pub config: RalphConfig,
}

impl RalphEngine {
    /// Create a new Ralph engine
    pub fn new(prd_path: PathBuf, prd: PRD, config: RalphConfig) -> Self {
        let work_orders = prd
            .user_stories
            .into_iter()
            .map(|story| WorkOrder::from_user_story(story, &prd_path))
            .collect();

        Self {
            id: format!("ralph-{}", chrono::Utc::now().timestamp()),
            prd_path,
            work_orders,
            current_iteration: 0,
            max_iterations: config.max_iterations,
            started_at: chrono::Utc::now().to_rfc3339(),
            config,
        }
    }
}

/// Statistics about the work order queue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueStats {
    /// Total number of work orders
    pub total: usize,
    /// Number of pending work orders
    pub pending: usize,
    /// Number of executing work orders
    pub executing: usize,
    /// Number of completed work orders
    pub completed: usize,
    /// Number of failed work orders
    pub failed: usize,
}

/// Status information for the Ralph engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineStatus {
    /// Engine ID
    pub id: String,
    /// Current iteration
    pub iteration: u32,
    /// Maximum iterations
    pub max_iterations: u32,
    /// Queue statistics
    pub stats: QueueStats,
    /// When the engine started
    pub started_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ralph_config_defaults() {
        let config = RalphConfig::default();
        assert_eq!(config.max_iterations, 20);
        assert_eq!(config.retry_max_attempts, 3);
        assert_eq!(config.retry_base_delay_ms, 1000);
        assert_eq!(config.retry_max_delay_ms, 8000);
        assert_eq!(config.work_order_timeout_secs, 300);
    }

    #[test]
    fn test_work_order_status_display() {
        let status = WorkOrderStatus::Pending;
        assert_eq!(status.to_string(), "Pending");

        let status = WorkOrderStatus::Executing {
            started_at: "2024-01-01T00:00:00Z".to_string(),
            attempt: 1,
        };
        assert_eq!(status.to_string(), "Executing (attempt 1)");

        let status = WorkOrderStatus::Completed {
            completed_at: "2024-01-01T00:00:00Z".to_string(),
        };
        assert_eq!(status.to_string(), "Completed");

        let status = WorkOrderStatus::Failed {
            failed_at: "2024-01-01T00:00:00Z".to_string(),
            error: "test error".to_string(),
            retry_count: 2,
        };
        assert_eq!(status.to_string(), "Failed (2 retries)");
    }

    #[test]
    fn test_work_order_from_user_story() {
        let story = UserStory {
            id: "US-001".to_string(),
            title: "Test Story".to_string(),
            description: "Test description".to_string(),
            acceptance_criteria: vec!["Criterion 1".to_string()],
            technical_notes: "Technical notes".to_string(),
            depends_on: vec![],
            priority: 1,
            passes: false,
            notes: "".to_string(),
        };

        let prd_path = PathBuf::from("/tmp/test-prd");
        let work_order = WorkOrder::from_user_story(story, &prd_path);

        assert_eq!(work_order.id, "US-001");
        assert_eq!(work_order.title, "Test Story");
        assert_eq!(work_order.priority, 1);
        assert_eq!(work_order.status, WorkOrderStatus::Pending);
        assert_eq!(work_order.prd_path, prd_path);
    }

    #[test]
    fn test_ralph_engine_new() {
        let prd = PRD {
            project: "Test Project".to_string(),
            branch_name: "test-branch".to_string(),
            description: "Test PRD".to_string(),
            user_stories: vec![UserStory {
                id: "US-001".to_string(),
                title: "Story 1".to_string(),
                description: "Description".to_string(),
                acceptance_criteria: vec![],
                technical_notes: "".to_string(),
                depends_on: vec![],
                priority: 1,
                passes: false,
                notes: "".to_string(),
            }],
        };

        let config = RalphConfig::default();
        let prd_path = PathBuf::from("/tmp/test-prd");
        let engine = RalphEngine::new(prd_path.clone(), prd, config);

        assert_eq!(engine.prd_path, prd_path);
        assert_eq!(engine.work_orders.len(), 1);
        assert_eq!(engine.current_iteration, 0);
        assert_eq!(engine.max_iterations, 20);
    }

    #[test]
    fn test_user_story_serialization() {
        let story = UserStory {
            id: "US-001".to_string(),
            title: "Test".to_string(),
            description: "Desc".to_string(),
            acceptance_criteria: vec!["AC1".to_string()],
            technical_notes: "Notes".to_string(),
            depends_on: vec!["US-000".to_string()],
            priority: 1,
            passes: false,
            notes: "".to_string(),
        };

        let json = serde_json::to_string(&story).unwrap();
        let deserialized: UserStory = serde_json::from_str(&json).unwrap();

        assert_eq!(story.id, deserialized.id);
        assert_eq!(story.acceptance_criteria, deserialized.acceptance_criteria);
        assert_eq!(story.depends_on, deserialized.depends_on);
    }
}
