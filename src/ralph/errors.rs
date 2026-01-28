use crate::core::errors::ShardsError;

/// Ralph Loop engine errors
#[derive(Debug, thiserror::Error)]
pub enum RalphError {
    #[error("PRD not found at path: {path}")]
    PrdNotFound { path: String },

    #[error("Invalid PRD format: {message}")]
    InvalidPrd { message: String },

    #[error("Work order '{id}' not found")]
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

    #[error("IO operation failed: {source}")]
    IoError {
        #[from]
        source: std::io::Error,
    },

    #[error("JSON serialization/deserialization failed: {source}")]
    JsonError {
        #[from]
        source: serde_json::Error,
    },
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
            RalphError::IoError { .. } => "RALPH_IO_ERROR",
            RalphError::JsonError { .. } => "RALPH_JSON_ERROR",
        }
    }

    fn is_user_error(&self) -> bool {
        matches!(
            self,
            RalphError::PrdNotFound { .. }
                | RalphError::InvalidPrd { .. }
                | RalphError::DependencyCycle { .. }
                | RalphError::AllWorkOrdersBlocked
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ralph_error_display() {
        let error = RalphError::PrdNotFound {
            path: "/tmp/missing-prd".to_string(),
        };
        assert_eq!(error.to_string(), "PRD not found at path: /tmp/missing-prd");
        assert_eq!(error.error_code(), "RALPH_PRD_NOT_FOUND");
        assert!(error.is_user_error());
    }

    #[test]
    fn test_invalid_prd_error() {
        let error = RalphError::InvalidPrd {
            message: "missing required field 'project'".to_string(),
        };
        assert_eq!(error.to_string(), "Invalid PRD format: missing required field 'project'");
        assert_eq!(error.error_code(), "RALPH_INVALID_PRD");
        assert!(error.is_user_error());
    }

    #[test]
    fn test_work_order_not_found() {
        let error = RalphError::WorkOrderNotFound {
            id: "US-999".to_string(),
        };
        assert_eq!(error.to_string(), "Work order 'US-999' not found");
        assert_eq!(error.error_code(), "RALPH_WORK_ORDER_NOT_FOUND");
        assert!(!error.is_user_error());
    }

    #[test]
    fn test_dependency_cycle() {
        let error = RalphError::DependencyCycle {
            cycle: "US-001 -> US-002 -> US-001".to_string(),
        };
        assert_eq!(error.to_string(), "Dependency cycle detected: US-001 -> US-002 -> US-001");
        assert_eq!(error.error_code(), "RALPH_DEPENDENCY_CYCLE");
        assert!(error.is_user_error());
    }

    #[test]
    fn test_max_iterations_reached() {
        let error = RalphError::MaxIterationsReached { max: 20 };
        assert_eq!(error.to_string(), "Max iterations (20) reached");
        assert_eq!(error.error_code(), "RALPH_MAX_ITERATIONS");
        assert!(!error.is_user_error());
    }

    #[test]
    fn test_execution_failed() {
        let error = RalphError::ExecutionFailed {
            message: "agent crashed".to_string(),
        };
        assert_eq!(error.to_string(), "Work order execution failed: agent crashed");
        assert_eq!(error.error_code(), "RALPH_EXECUTION_FAILED");
    }

    #[test]
    fn test_all_work_orders_blocked() {
        let error = RalphError::AllWorkOrdersBlocked;
        assert_eq!(error.to_string(), "All work orders blocked by dependencies");
        assert_eq!(error.error_code(), "RALPH_ALL_BLOCKED");
        assert!(error.is_user_error());
    }
}
