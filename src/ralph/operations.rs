use crate::ralph::errors::RalphError;
use crate::ralph::types::{WorkOrder, WorkOrderStatus, WorkOrderEvent, PRD};
use std::collections::{HashMap, HashSet};

/// Validate PRD structure (pure function, no I/O)
///
/// Checks for:
/// - Duplicate story IDs
/// - Dependencies referencing existing stories
/// - Circular dependencies (using topological sort)
/// - Valid priority values
pub fn validate_prd(prd: &PRD) -> Result<(), RalphError> {
    // Check for duplicate story IDs
    let mut seen_ids = HashSet::new();
    for story in &prd.user_stories {
        if !seen_ids.insert(&story.id) {
            return Err(RalphError::InvalidPrd {
                message: format!("Duplicate story ID: {}", story.id),
            });
        }
    }

    // Build dependency map for validation
    let story_ids: HashSet<&String> = prd.user_stories.iter().map(|s| &s.id).collect();

    for story in &prd.user_stories {
        // Validate dependencies reference existing stories
        for dep in &story.depends_on {
            if !story_ids.contains(dep) {
                return Err(RalphError::InvalidPrd {
                    message: format!("Story '{}' depends on non-existent story '{}'", story.id, dep),
                });
            }
        }
    }

    // Check for circular dependencies using DFS
    detect_cycles(&prd.user_stories)?;

    Ok(())
}

/// Detect circular dependencies in user stories using DFS
fn detect_cycles(stories: &[crate::ralph::types::UserStory]) -> Result<(), RalphError> {
    let mut dep_map: HashMap<&str, Vec<&str>> = HashMap::new();

    for story in stories {
        dep_map.insert(
            &story.id,
            story.depends_on.iter().map(|s| s.as_str()).collect(),
        );
    }

    let mut visited = HashSet::new();
    let mut rec_stack = HashSet::new();
    let mut path: Vec<String> = Vec::new();

    for story in stories {
        if !visited.contains(story.id.as_str()) {
            if detect_cycle_dfs(&story.id, &dep_map, &mut visited, &mut rec_stack, &mut path)? {
                return Err(RalphError::DependencyCycle {
                    cycle: path.join(" -> "),
                });
            }
        }
    }

    Ok(())
}

fn detect_cycle_dfs<'a>(
    node: &'a str,
    dep_map: &HashMap<&'a str, Vec<&'a str>>,
    visited: &mut HashSet<&'a str>,
    rec_stack: &mut HashSet<&'a str>,
    path: &mut Vec<String>,
) -> Result<bool, RalphError> {
    visited.insert(node);
    rec_stack.insert(node);
    path.push(node.to_string());

    if let Some(deps) = dep_map.get(node) {
        for dep in deps {
            if !visited.contains(*dep) {
                if detect_cycle_dfs(dep, dep_map, visited, rec_stack, path)? {
                    return Ok(true);
                }
            } else if rec_stack.contains(*dep) {
                // Cycle detected
                path.push((*dep).to_string());
                return Ok(true);
            }
        }
    }

    rec_stack.remove(node);
    path.pop();
    Ok(false)
}

/// Find the next work order to execute (pure function)
///
/// Returns the highest priority work order that:
/// - Has status Pending
/// - Has all dependencies completed
///
/// Priority is determined by the priority field (lower number = higher priority)
pub fn find_next_work_order(work_orders: &[WorkOrder]) -> Option<&WorkOrder> {
    // Build set of completed work order IDs
    let completed_ids: HashSet<&str> = work_orders
        .iter()
        .filter_map(|wo| {
            if matches!(wo.status, WorkOrderStatus::Completed { .. }) {
                Some(wo.id.as_str())
            } else {
                None
            }
        })
        .collect();

    // Find pending work orders with all dependencies met
    work_orders
        .iter()
        .filter(|wo| matches!(wo.status, WorkOrderStatus::Pending))
        .filter(|wo| {
            // All dependencies must be completed
            wo.depends_on.iter().all(|dep| completed_ids.contains(dep.as_str()))
        })
        .min_by_key(|wo| wo.priority)
}

/// Check if all work orders are complete (pure function)
pub fn all_work_orders_complete(work_orders: &[WorkOrder]) -> bool {
    work_orders.iter().all(|wo| matches!(wo.status, WorkOrderStatus::Completed { .. }))
}

/// Check if all remaining work orders are blocked (pure function)
///
/// Returns true if there are pending work orders but none can be executed
/// due to dependency blockers
pub fn all_work_orders_blocked(work_orders: &[WorkOrder]) -> bool {
    let has_pending = work_orders.iter().any(|wo| matches!(wo.status, WorkOrderStatus::Pending));

    if !has_pending {
        return false;
    }

    // Check if we can find any executable work order
    find_next_work_order(work_orders).is_none()
}

/// Check if a work order should retry (pure function)
pub fn should_retry_work_order(work_order: &WorkOrder, max_retries: u32) -> bool {
    match &work_order.status {
        WorkOrderStatus::Failed { retry_count, .. } => *retry_count < max_retries,
        _ => false,
    }
}

/// Calculate retry delay using exponential backoff (pure function)
///
/// Formula: delay = base_delay * 2^attempt, capped at max_delay
pub fn calculate_retry_delay(attempt: u32, base_delay_ms: u64, max_delay_ms: u64) -> u64 {
    let delay = base_delay_ms.saturating_mul(2u64.saturating_pow(attempt));
    delay.min(max_delay_ms)
}

/// Transition work order status based on event (pure function)
///
/// Implements type-safe state transitions for the work order state machine
pub fn transition_work_order_status(
    current: WorkOrderStatus,
    event: WorkOrderEvent,
) -> WorkOrderStatus {
    match (current, event) {
        (WorkOrderStatus::Pending, WorkOrderEvent::Start { attempt }) => {
            WorkOrderStatus::Executing {
                started_at: chrono::Utc::now().to_rfc3339(),
                attempt,
            }
        }
        (WorkOrderStatus::Executing { .. }, WorkOrderEvent::Complete) => {
            WorkOrderStatus::Completed {
                completed_at: chrono::Utc::now().to_rfc3339(),
            }
        }
        (WorkOrderStatus::Executing { .. }, WorkOrderEvent::Fail { error, retry_count }) => {
            WorkOrderStatus::Failed {
                failed_at: chrono::Utc::now().to_rfc3339(),
                error,
                retry_count,
            }
        }
        (WorkOrderStatus::Failed { .. }, WorkOrderEvent::Start { attempt }) => {
            // Allow retrying a failed work order
            WorkOrderStatus::Executing {
                started_at: chrono::Utc::now().to_rfc3339(),
                attempt,
            }
        }
        // Invalid transitions - keep current state
        (current_status, _) => current_status,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ralph::types::UserStory;
    use std::path::PathBuf;

    fn create_test_story(id: &str, priority: u32, depends_on: Vec<String>) -> UserStory {
        UserStory {
            id: id.to_string(),
            title: format!("Story {}", id),
            description: "Test description".to_string(),
            acceptance_criteria: vec!["AC1".to_string()],
            technical_notes: "".to_string(),
            depends_on,
            priority,
            passes: false,
            notes: "".to_string(),
        }
    }

    #[test]
    fn test_validate_prd_valid() {
        let prd = PRD {
            project: "Test".to_string(),
            branch_name: "test".to_string(),
            description: "Test PRD".to_string(),
            user_stories: vec![
                create_test_story("US-001", 1, vec![]),
                create_test_story("US-002", 2, vec!["US-001".to_string()]),
            ],
        };

        assert!(validate_prd(&prd).is_ok());
    }

    #[test]
    fn test_validate_prd_duplicate_ids() {
        let prd = PRD {
            project: "Test".to_string(),
            branch_name: "test".to_string(),
            description: "Test PRD".to_string(),
            user_stories: vec![
                create_test_story("US-001", 1, vec![]),
                create_test_story("US-001", 2, vec![]),
            ],
        };

        let result = validate_prd(&prd);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Duplicate story ID"));
    }

    #[test]
    fn test_validate_prd_missing_dependency() {
        let prd = PRD {
            project: "Test".to_string(),
            branch_name: "test".to_string(),
            description: "Test PRD".to_string(),
            user_stories: vec![
                create_test_story("US-001", 1, vec!["US-999".to_string()]),
            ],
        };

        let result = validate_prd(&prd);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("non-existent story"));
    }

    #[test]
    fn test_validate_prd_circular_dependency() {
        let prd = PRD {
            project: "Test".to_string(),
            branch_name: "test".to_string(),
            description: "Test PRD".to_string(),
            user_stories: vec![
                create_test_story("US-001", 1, vec!["US-002".to_string()]),
                create_test_story("US-002", 2, vec!["US-001".to_string()]),
            ],
        };

        let result = validate_prd(&prd);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Dependency cycle"));
    }

    #[test]
    fn test_find_next_work_order_by_priority() {
        let prd_path = PathBuf::from("/tmp/test");
        let work_orders = vec![
            WorkOrder::from_user_story(create_test_story("US-001", 3, vec![]), &prd_path),
            WorkOrder::from_user_story(create_test_story("US-002", 1, vec![]), &prd_path),
            WorkOrder::from_user_story(create_test_story("US-003", 2, vec![]), &prd_path),
        ];

        let next = find_next_work_order(&work_orders);
        assert!(next.is_some());
        assert_eq!(next.unwrap().id, "US-002"); // Lowest priority number
    }

    #[test]
    fn test_find_next_work_order_respects_dependencies() {
        let prd_path = PathBuf::from("/tmp/test");
        let mut work_orders = vec![
            WorkOrder::from_user_story(create_test_story("US-001", 1, vec![]), &prd_path),
            WorkOrder::from_user_story(create_test_story("US-002", 2, vec!["US-001".to_string()]), &prd_path),
        ];

        // US-001 is next (no dependencies)
        let next = find_next_work_order(&work_orders);
        assert_eq!(next.unwrap().id, "US-001");

        // Mark US-001 as completed
        work_orders[0].status = WorkOrderStatus::Completed {
            completed_at: chrono::Utc::now().to_rfc3339(),
        };

        // Now US-002 should be next
        let next = find_next_work_order(&work_orders);
        assert_eq!(next.unwrap().id, "US-002");
    }

    #[test]
    fn test_find_next_work_order_blocked() {
        let prd_path = PathBuf::from("/tmp/test");
        let mut work_orders = vec![
            WorkOrder::from_user_story(create_test_story("US-001", 1, vec![]), &prd_path),
            WorkOrder::from_user_story(create_test_story("US-002", 2, vec!["US-001".to_string()]), &prd_path),
        ];

        // Mark US-001 as executing (not completed)
        work_orders[0].status = WorkOrderStatus::Executing {
            started_at: chrono::Utc::now().to_rfc3339(),
            attempt: 1,
        };

        // US-002 should be blocked (depends on US-001)
        let next = find_next_work_order(&work_orders);
        assert!(next.is_none());
    }

    #[test]
    fn test_all_work_orders_complete() {
        let prd_path = PathBuf::from("/tmp/test");
        let mut work_orders = vec![
            WorkOrder::from_user_story(create_test_story("US-001", 1, vec![]), &prd_path),
            WorkOrder::from_user_story(create_test_story("US-002", 2, vec![]), &prd_path),
        ];

        assert!(!all_work_orders_complete(&work_orders));

        work_orders[0].status = WorkOrderStatus::Completed {
            completed_at: chrono::Utc::now().to_rfc3339(),
        };
        work_orders[1].status = WorkOrderStatus::Completed {
            completed_at: chrono::Utc::now().to_rfc3339(),
        };

        assert!(all_work_orders_complete(&work_orders));
    }

    #[test]
    fn test_calculate_retry_delay_exponential_backoff() {
        let base_delay = 1000;
        let max_delay = 8000;

        assert_eq!(calculate_retry_delay(0, base_delay, max_delay), 1000);  // 1000 * 2^0
        assert_eq!(calculate_retry_delay(1, base_delay, max_delay), 2000);  // 1000 * 2^1
        assert_eq!(calculate_retry_delay(2, base_delay, max_delay), 4000);  // 1000 * 2^2
        assert_eq!(calculate_retry_delay(3, base_delay, max_delay), 8000);  // 1000 * 2^3
        assert_eq!(calculate_retry_delay(4, base_delay, max_delay), 8000);  // Capped at max
        assert_eq!(calculate_retry_delay(10, base_delay, max_delay), 8000); // Capped at max
    }

    #[test]
    fn test_should_retry_work_order() {
        let prd_path = PathBuf::from("/tmp/test");
        let mut work_order = WorkOrder::from_user_story(create_test_story("US-001", 1, vec![]), &prd_path);

        // Pending work order - no retry
        assert!(!should_retry_work_order(&work_order, 3));

        // Failed with 0 retries - should retry
        work_order.status = WorkOrderStatus::Failed {
            failed_at: chrono::Utc::now().to_rfc3339(),
            error: "test error".to_string(),
            retry_count: 0,
        };
        assert!(should_retry_work_order(&work_order, 3));

        // Failed with 2 retries - should retry (max is 3)
        work_order.status = WorkOrderStatus::Failed {
            failed_at: chrono::Utc::now().to_rfc3339(),
            error: "test error".to_string(),
            retry_count: 2,
        };
        assert!(should_retry_work_order(&work_order, 3));

        // Failed with 3 retries - should not retry
        work_order.status = WorkOrderStatus::Failed {
            failed_at: chrono::Utc::now().to_rfc3339(),
            error: "test error".to_string(),
            retry_count: 3,
        };
        assert!(!should_retry_work_order(&work_order, 3));
    }

    #[test]
    fn test_transition_work_order_status() {
        // Pending -> Executing
        let status = WorkOrderStatus::Pending;
        let new_status = transition_work_order_status(status, WorkOrderEvent::Start { attempt: 1 });
        assert!(matches!(new_status, WorkOrderStatus::Executing { attempt: 1, .. }));

        // Executing -> Completed
        let status = WorkOrderStatus::Executing {
            started_at: chrono::Utc::now().to_rfc3339(),
            attempt: 1,
        };
        let new_status = transition_work_order_status(status, WorkOrderEvent::Complete);
        assert!(matches!(new_status, WorkOrderStatus::Completed { .. }));

        // Executing -> Failed
        let status = WorkOrderStatus::Executing {
            started_at: chrono::Utc::now().to_rfc3339(),
            attempt: 1,
        };
        let new_status = transition_work_order_status(
            status,
            WorkOrderEvent::Fail {
                error: "test error".to_string(),
                retry_count: 1,
            },
        );
        assert!(matches!(new_status, WorkOrderStatus::Failed { retry_count: 1, .. }));

        // Failed -> Executing (retry)
        let status = WorkOrderStatus::Failed {
            failed_at: chrono::Utc::now().to_rfc3339(),
            error: "test error".to_string(),
            retry_count: 1,
        };
        let new_status = transition_work_order_status(status, WorkOrderEvent::Start { attempt: 2 });
        assert!(matches!(new_status, WorkOrderStatus::Executing { attempt: 2, .. }));
    }

    #[test]
    fn test_all_work_orders_blocked() {
        let prd_path = PathBuf::from("/tmp/test");
        let mut work_orders = vec![
            WorkOrder::from_user_story(create_test_story("US-001", 1, vec!["US-002".to_string()]), &prd_path),
            WorkOrder::from_user_story(create_test_story("US-002", 2, vec!["US-001".to_string()]), &prd_path),
        ];

        // Both pending but have circular dependencies - blocked
        assert!(all_work_orders_blocked(&work_orders));

        // If one completes, no longer blocked
        work_orders[0].status = WorkOrderStatus::Completed {
            completed_at: chrono::Utc::now().to_rfc3339(),
        };
        assert!(!all_work_orders_blocked(&work_orders));
    }
}
