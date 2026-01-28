use crate::ralph::errors::RalphError;
use crate::ralph::operations::{find_next_work_order, all_work_orders_complete};
use crate::ralph::types::{WorkOrder, WorkOrderStatus, QueueStats, UserStory};
use std::path::PathBuf;

/// Work order queue with priority and dependency handling
pub struct WorkOrderQueue {
    work_orders: Vec<WorkOrder>,
}

impl WorkOrderQueue {
    /// Create a new work order queue from user stories
    pub fn new(user_stories: Vec<UserStory>, prd_path: &PathBuf) -> Self {
        let work_orders = user_stories
            .into_iter()
            .map(|story| WorkOrder::from_user_story(story, prd_path))
            .collect();

        Self { work_orders }
    }

    /// Get the next work order to execute
    ///
    /// Returns a mutable reference to the highest priority work order
    /// that has all dependencies completed
    pub fn next(&mut self) -> Option<&mut WorkOrder> {
        // Find the next work order using immutable reference
        let next_id = find_next_work_order(&self.work_orders).map(|wo| wo.id.clone())?;

        // Find and return mutable reference
        self.work_orders.iter_mut().find(|wo| wo.id == next_id)
    }

    /// Get a work order by ID
    pub fn get_by_id(&self, id: &str) -> Option<&WorkOrder> {
        self.work_orders.iter().find(|wo| wo.id == id)
    }

    /// Get a mutable work order by ID
    pub fn get_by_id_mut(&mut self, id: &str) -> Option<&mut WorkOrder> {
        self.work_orders.iter_mut().find(|wo| wo.id == id)
    }

    /// Update work order status
    pub fn update_status(&mut self, id: &str, status: WorkOrderStatus) -> Result<(), RalphError> {
        let work_order = self.get_by_id_mut(id).ok_or_else(|| RalphError::WorkOrderNotFound {
            id: id.to_string(),
        })?;

        work_order.status = status;
        Ok(())
    }

    /// Check if all work orders are complete
    pub fn all_complete(&self) -> bool {
        all_work_orders_complete(&self.work_orders)
    }

    /// Get queue statistics
    pub fn stats(&self) -> QueueStats {
        let mut stats = QueueStats {
            total: self.work_orders.len(),
            pending: 0,
            executing: 0,
            completed: 0,
            failed: 0,
        };

        for wo in &self.work_orders {
            match &wo.status {
                WorkOrderStatus::Pending => stats.pending += 1,
                WorkOrderStatus::Executing { .. } => stats.executing += 1,
                WorkOrderStatus::Completed { .. } => stats.completed += 1,
                WorkOrderStatus::Failed { .. } => stats.failed += 1,
            }
        }

        stats
    }

    /// Get all work orders (immutable)
    pub fn work_orders(&self) -> &[WorkOrder] {
        &self.work_orders
    }

    /// Get all work orders (mutable)
    pub fn work_orders_mut(&mut self) -> &mut Vec<WorkOrder> {
        &mut self.work_orders
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ralph::types::UserStory;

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
    fn test_queue_creation() {
        let stories = vec![
            create_test_story("US-001", 1, vec![]),
            create_test_story("US-002", 2, vec![]),
        ];

        let prd_path = PathBuf::from("/tmp/test");
        let queue = WorkOrderQueue::new(stories, &prd_path);

        assert_eq!(queue.work_orders().len(), 2);
        assert_eq!(queue.stats().total, 2);
        assert_eq!(queue.stats().pending, 2);
    }

    #[test]
    fn test_queue_next() {
        let stories = vec![
            create_test_story("US-001", 3, vec![]),
            create_test_story("US-002", 1, vec![]),
            create_test_story("US-003", 2, vec![]),
        ];

        let prd_path = PathBuf::from("/tmp/test");
        let mut queue = WorkOrderQueue::new(stories, &prd_path);

        // Should return US-002 (lowest priority number)
        let next = queue.next();
        assert!(next.is_some());
        assert_eq!(next.unwrap().id, "US-002");
    }

    #[test]
    fn test_queue_get_by_id() {
        let stories = vec![create_test_story("US-001", 1, vec![])];

        let prd_path = PathBuf::from("/tmp/test");
        let queue = WorkOrderQueue::new(stories, &prd_path);

        assert!(queue.get_by_id("US-001").is_some());
        assert!(queue.get_by_id("US-999").is_none());
    }

    #[test]
    fn test_queue_update_status() {
        let stories = vec![create_test_story("US-001", 1, vec![])];

        let prd_path = PathBuf::from("/tmp/test");
        let mut queue = WorkOrderQueue::new(stories, &prd_path);

        let new_status = WorkOrderStatus::Completed {
            completed_at: chrono::Utc::now().to_rfc3339(),
        };

        assert!(queue.update_status("US-001", new_status.clone()).is_ok());
        assert_eq!(queue.get_by_id("US-001").unwrap().status, new_status);

        // Non-existent ID should error
        assert!(queue.update_status("US-999", new_status).is_err());
    }

    #[test]
    fn test_queue_all_complete() {
        let stories = vec![
            create_test_story("US-001", 1, vec![]),
            create_test_story("US-002", 2, vec![]),
        ];

        let prd_path = PathBuf::from("/tmp/test");
        let mut queue = WorkOrderQueue::new(stories, &prd_path);

        assert!(!queue.all_complete());

        // Complete both
        let completed_status = WorkOrderStatus::Completed {
            completed_at: chrono::Utc::now().to_rfc3339(),
        };
        queue.update_status("US-001", completed_status.clone()).unwrap();
        queue.update_status("US-002", completed_status).unwrap();

        assert!(queue.all_complete());
    }

    #[test]
    fn test_queue_stats() {
        let stories = vec![
            create_test_story("US-001", 1, vec![]),
            create_test_story("US-002", 2, vec![]),
            create_test_story("US-003", 3, vec![]),
        ];

        let prd_path = PathBuf::from("/tmp/test");
        let mut queue = WorkOrderQueue::new(stories, &prd_path);

        let stats = queue.stats();
        assert_eq!(stats.total, 3);
        assert_eq!(stats.pending, 3);
        assert_eq!(stats.executing, 0);
        assert_eq!(stats.completed, 0);
        assert_eq!(stats.failed, 0);

        // Update statuses
        queue.update_status("US-001", WorkOrderStatus::Executing {
            started_at: chrono::Utc::now().to_rfc3339(),
            attempt: 1,
        }).unwrap();

        queue.update_status("US-002", WorkOrderStatus::Completed {
            completed_at: chrono::Utc::now().to_rfc3339(),
        }).unwrap();

        queue.update_status("US-003", WorkOrderStatus::Failed {
            failed_at: chrono::Utc::now().to_rfc3339(),
            error: "test".to_string(),
            retry_count: 1,
        }).unwrap();

        let stats = queue.stats();
        assert_eq!(stats.pending, 0);
        assert_eq!(stats.executing, 1);
        assert_eq!(stats.completed, 1);
        assert_eq!(stats.failed, 1);
    }
}
