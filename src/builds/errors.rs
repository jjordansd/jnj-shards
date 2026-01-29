use crate::core::errors::ShardsError;
use std::path::PathBuf;

/// Errors related to build execution monitoring.
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    /// Build with the specified ID was not found.
    #[error("Build '{id}' not found")]
    BuildNotFound { id: String },

    /// Invalid build ID format.
    #[error("Invalid build ID '{id}': {reason}")]
    InvalidBuildId { id: String, reason: String },

    /// Build monitoring failed to start or continue.
    #[error("Build monitoring failed: {message}")]
    MonitoringFailed { message: String },

    /// Failed to collect metrics for the build process.
    #[error("Metrics unavailable for build '{build_id}': {reason}")]
    MetricsUnavailable { build_id: String, reason: String },

    /// Database operation failed.
    #[error("Database operation failed: {message}")]
    DatabaseError { message: String },

    /// Process associated with the build was not found.
    #[error("Process {pid} not found for build '{build_id}'")]
    ProcessNotFound { pid: u32, build_id: String },

    /// Failed to parse build output.
    #[error("Failed to parse build output: {message}")]
    OutputParsingFailed { message: String },

    /// IO error occurred during build monitoring.
    #[error("IO error: {source}")]
    IoError {
        #[from]
        source: std::io::Error,
    },

    /// JSON serialization/deserialization error.
    #[error("JSON error: {source}")]
    JsonError {
        #[from]
        source: serde_json::Error,
    },

    /// Failed to create build database directory.
    #[error("Failed to create build database directory at '{path}': {reason}")]
    DatabaseInitFailed { path: PathBuf, reason: String },

    /// Build query returned no results.
    #[error("No builds found matching the specified filters")]
    NoBuildsFound,

    /// Invalid query parameters.
    #[error("Invalid query: {message}")]
    InvalidQuery { message: String },
}

impl ShardsError for BuildError {
    fn error_code(&self) -> &'static str {
        match self {
            BuildError::BuildNotFound { .. } => "BUILD_NOT_FOUND",
            BuildError::InvalidBuildId { .. } => "INVALID_BUILD_ID",
            BuildError::MonitoringFailed { .. } => "MONITORING_FAILED",
            BuildError::MetricsUnavailable { .. } => "METRICS_UNAVAILABLE",
            BuildError::DatabaseError { .. } => "DATABASE_ERROR",
            BuildError::ProcessNotFound { .. } => "PROCESS_NOT_FOUND",
            BuildError::OutputParsingFailed { .. } => "OUTPUT_PARSING_FAILED",
            BuildError::IoError { .. } => "IO_ERROR",
            BuildError::JsonError { .. } => "JSON_ERROR",
            BuildError::DatabaseInitFailed { .. } => "DATABASE_INIT_FAILED",
            BuildError::NoBuildsFound => "NO_BUILDS_FOUND",
            BuildError::InvalidQuery { .. } => "INVALID_QUERY",
        }
    }

    fn is_user_error(&self) -> bool {
        matches!(
            self,
            BuildError::BuildNotFound { .. }
                | BuildError::InvalidBuildId { .. }
                | BuildError::NoBuildsFound
                | BuildError::InvalidQuery { .. }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_not_found_error() {
        let error = BuildError::BuildNotFound {
            id: "build-123".to_string(),
        };
        assert_eq!(error.to_string(), "Build 'build-123' not found");
        assert_eq!(error.error_code(), "BUILD_NOT_FOUND");
        assert!(error.is_user_error());
    }

    #[test]
    fn test_invalid_build_id_error() {
        let error = BuildError::InvalidBuildId {
            id: "invalid".to_string(),
            reason: "not a valid UUID".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "Invalid build ID 'invalid': not a valid UUID"
        );
        assert_eq!(error.error_code(), "INVALID_BUILD_ID");
        assert!(error.is_user_error());
    }

    #[test]
    fn test_monitoring_failed_error() {
        let error = BuildError::MonitoringFailed {
            message: "process exited unexpectedly".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "Build monitoring failed: process exited unexpectedly"
        );
        assert_eq!(error.error_code(), "MONITORING_FAILED");
        assert!(!error.is_user_error());
    }

    #[test]
    fn test_metrics_unavailable_error() {
        let error = BuildError::MetricsUnavailable {
            build_id: "build-456".to_string(),
            reason: "process not accessible".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "Metrics unavailable for build 'build-456': process not accessible"
        );
        assert_eq!(error.error_code(), "METRICS_UNAVAILABLE");
    }

    #[test]
    fn test_database_error() {
        let error = BuildError::DatabaseError {
            message: "failed to write JSON".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "Database operation failed: failed to write JSON"
        );
        assert_eq!(error.error_code(), "DATABASE_ERROR");
        assert!(!error.is_user_error());
    }

    #[test]
    fn test_process_not_found_error() {
        let error = BuildError::ProcessNotFound {
            pid: 12345,
            build_id: "build-789".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "Process 12345 not found for build 'build-789'"
        );
        assert_eq!(error.error_code(), "PROCESS_NOT_FOUND");
    }

    #[test]
    fn test_output_parsing_failed() {
        let error = BuildError::OutputParsingFailed {
            message: "unexpected format".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "Failed to parse build output: unexpected format"
        );
        assert_eq!(error.error_code(), "OUTPUT_PARSING_FAILED");
    }

    #[test]
    fn test_database_init_failed() {
        let error = BuildError::DatabaseInitFailed {
            path: PathBuf::from("/tmp/builds"),
            reason: "permission denied".to_string(),
        };
        assert!(error
            .to_string()
            .contains("Failed to create build database directory"));
        assert_eq!(error.error_code(), "DATABASE_INIT_FAILED");
    }

    #[test]
    fn test_no_builds_found() {
        let error = BuildError::NoBuildsFound;
        assert_eq!(
            error.to_string(),
            "No builds found matching the specified filters"
        );
        assert_eq!(error.error_code(), "NO_BUILDS_FOUND");
        assert!(error.is_user_error());
    }

    #[test]
    fn test_invalid_query() {
        let error = BuildError::InvalidQuery {
            message: "invalid date range".to_string(),
        };
        assert_eq!(error.to_string(), "Invalid query: invalid date range");
        assert_eq!(error.error_code(), "INVALID_QUERY");
        assert!(error.is_user_error());
    }
}
