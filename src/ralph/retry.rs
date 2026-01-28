use crate::ralph::operations::{calculate_retry_delay, should_retry_work_order};
use crate::ralph::types::{RalphConfig, WorkOrder};
use std::time::Duration;

/// Retry policy for work order execution
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
}

impl RetryPolicy {
    /// Create retry policy from Ralph config
    pub fn from_config(config: &RalphConfig) -> Self {
        Self {
            max_attempts: config.retry_max_attempts,
            base_delay_ms: config.retry_base_delay_ms,
            max_delay_ms: config.retry_max_delay_ms,
        }
    }

    /// Check if a work order should be retried
    pub fn should_retry(&self, work_order: &WorkOrder) -> bool {
        should_retry_work_order(work_order, self.max_attempts)
    }

    /// Calculate the delay before next retry attempt
    pub fn next_delay(&self, attempt: u32) -> Duration {
        let delay_ms = calculate_retry_delay(attempt, self.base_delay_ms, self.max_delay_ms);
        Duration::from_millis(delay_ms)
    }
}

/// Classify errors as retryable or permanent
///
/// Retryable errors:
/// - Timeouts
/// - Network failures
/// - Temporary failures
/// - Resource exhaustion
///
/// Non-retryable errors:
/// - Validation errors
/// - Dependency errors
/// - Configuration errors
pub fn is_retryable_error(error: &str) -> bool {
    let error_lower = error.to_lowercase();

    // Retryable error patterns
    error_lower.contains("timeout")
        || error_lower.contains("network")
        || error_lower.contains("temporary")
        || error_lower.contains("connection")
        || error_lower.contains("unavailable")
        || error_lower.contains("too many")
        || error_lower.contains("rate limit")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ralph::types::{UserStory, WorkOrderStatus};
    use std::path::PathBuf;

    fn create_test_config() -> RalphConfig {
        RalphConfig {
            max_iterations: 20,
            retry_max_attempts: 3,
            retry_base_delay_ms: 1000,
            retry_max_delay_ms: 8000,
            work_order_timeout_secs: 300,
        }
    }

    fn create_test_work_order() -> WorkOrder {
        let story = UserStory {
            id: "US-001".to_string(),
            title: "Test Story".to_string(),
            description: "Test".to_string(),
            acceptance_criteria: vec![],
            technical_notes: "".to_string(),
            depends_on: vec![],
            priority: 1,
            passes: false,
            notes: "".to_string(),
        };

        WorkOrder::from_user_story(story, &PathBuf::from("/tmp/test"))
    }

    #[test]
    fn test_retry_policy_from_config() {
        let config = create_test_config();
        let policy = RetryPolicy::from_config(&config);

        assert_eq!(policy.max_attempts, 3);
        assert_eq!(policy.base_delay_ms, 1000);
        assert_eq!(policy.max_delay_ms, 8000);
    }

    #[test]
    fn test_retry_policy_should_retry() {
        let config = create_test_config();
        let policy = RetryPolicy::from_config(&config);
        let mut work_order = create_test_work_order();

        // Pending work order - no retry
        assert!(!policy.should_retry(&work_order));

        // Failed with 0 retries - should retry
        work_order.status = WorkOrderStatus::Failed {
            failed_at: chrono::Utc::now().to_rfc3339(),
            error: "test error".to_string(),
            retry_count: 0,
        };
        assert!(policy.should_retry(&work_order));

        // Failed with max retries - should not retry
        work_order.status = WorkOrderStatus::Failed {
            failed_at: chrono::Utc::now().to_rfc3339(),
            error: "test error".to_string(),
            retry_count: 3,
        };
        assert!(!policy.should_retry(&work_order));
    }

    #[test]
    fn test_retry_policy_next_delay() {
        let config = create_test_config();
        let policy = RetryPolicy::from_config(&config);

        assert_eq!(policy.next_delay(0), Duration::from_millis(1000));
        assert_eq!(policy.next_delay(1), Duration::from_millis(2000));
        assert_eq!(policy.next_delay(2), Duration::from_millis(4000));
        assert_eq!(policy.next_delay(3), Duration::from_millis(8000));
        assert_eq!(policy.next_delay(10), Duration::from_millis(8000)); // Capped
    }

    #[test]
    fn test_is_retryable_error() {
        // Retryable errors
        assert!(is_retryable_error("Connection timeout"));
        assert!(is_retryable_error("Network error occurred"));
        assert!(is_retryable_error("Temporary failure"));
        assert!(is_retryable_error("Service unavailable"));
        assert!(is_retryable_error("Too many requests"));
        assert!(is_retryable_error("Rate limit exceeded"));

        // Non-retryable errors
        assert!(!is_retryable_error("Validation failed"));
        assert!(!is_retryable_error("Invalid configuration"));
        assert!(!is_retryable_error("Dependency not found"));
        assert!(!is_retryable_error("Syntax error"));
    }

    #[test]
    fn test_is_retryable_error_case_insensitive() {
        assert!(is_retryable_error("TIMEOUT"));
        assert!(is_retryable_error("Network ERROR"));
        assert!(is_retryable_error("Temporary FAILURE"));
    }
}
