use crate::core::errors::ShardsResult;
use crate::ralph::errors::RalphError;
use crate::ralph::operations::{all_work_orders_blocked, validate_prd};
use crate::ralph::queue::WorkOrderQueue;
use crate::ralph::retry::RetryPolicy;
use crate::ralph::state::{load_engine_state, save_engine_state, update_prd_json, append_progress};
use crate::ralph::types::{EngineStatus, PRD, RalphConfig, RalphEngine, WorkOrderStatus, WorkOrderEvent};
use crate::ralph::operations::transition_work_order_status;
use crate::ralph::execution::execute_work_order;
use std::fs;
use std::path::PathBuf;

/// Start the Ralph Loop engine
///
/// Orchestrates the complete work order processing loop
pub fn start_ralph_engine(prd_path: PathBuf, config: RalphConfig) -> ShardsResult<()> {
    tracing::info!(
        event = "ralph.engine.start_initiated",
        prd_path = %prd_path.display()
    );

    // Load PRD from prd.json
    let prd_json_path = prd_path.join("prd.json");
    if !prd_json_path.exists() {
        return Err(Box::new(RalphError::PrdNotFound {
            path: prd_json_path.display().to_string(),
        }));
    }

    let prd_json = fs::read_to_string(&prd_json_path)?;
    let prd: PRD = serde_json::from_str(&prd_json)?;

    // Validate PRD structure
    validate_prd(&prd)?;

    tracing::info!(
        event = "ralph.prd.load_completed",
        stories = prd.user_stories.len()
    );

    // Create or load engine state
    let mut engine = RalphEngine::new(prd_path.clone(), prd, config.clone());
    let mut queue = WorkOrderQueue::new(engine.work_orders.clone(), &prd_path);
    let retry_policy = RetryPolicy::from_config(&config);

    tracing::info!(
        event = "ralph.queue.initialized",
        pending = queue.stats().pending
    );

    // Main loop
    while engine.current_iteration < engine.max_iterations {
        engine.current_iteration += 1;

        tracing::info!(
            event = "ralph.engine.iteration_started",
            iteration = engine.current_iteration
        );

        // Check if all complete
        if queue.all_complete() {
            tracing::info!(event = "ralph.engine.all_complete");
            break;
        }

        // Check if all blocked
        if all_work_orders_blocked(queue.work_orders()) {
            return Err(Box::new(RalphError::AllWorkOrdersBlocked));
        }

        // Find next work order
        let work_order = match queue.next() {
            Some(wo) => wo,
            None => {
                tracing::warn!(event = "ralph.engine.no_work_orders_ready");
                continue;
            }
        };

        let work_order_id = work_order.id.clone();

        // Transition to executing
        work_order.status = transition_work_order_status(
            work_order.status.clone(),
            WorkOrderEvent::Start { attempt: 1 },
        );

        tracing::info!(
            event = "ralph.work_order.execute_started",
            id = %work_order_id,
            title = %work_order.title
        );

        // Execute work order (stub implementation)
        let execution_result = execute_work_order(work_order, &config);

        // Handle result
        match execution_result {
            Ok(result) if result.success => {
                // Update status to completed
                work_order.status = transition_work_order_status(
                    work_order.status.clone(),
                    WorkOrderEvent::Complete,
                );

                // Update PRD JSON
                update_prd_json(&prd_path, work_order)?;

                // Append to progress
                append_progress(&prd_path, work_order, &result.learnings)?;

                tracing::info!(
                    event = "ralph.work_order.execute_completed",
                    id = %work_order_id
                );
            }
            Ok(_) | Err(_) => {
                // Handle failure
                let retry_count = match &work_order.status {
                    WorkOrderStatus::Failed { retry_count, .. } => *retry_count + 1,
                    _ => 1,
                };

                work_order.status = transition_work_order_status(
                    work_order.status.clone(),
                    WorkOrderEvent::Fail {
                        error: "Execution failed".to_string(),
                        retry_count,
                    },
                );

                // Check if should retry
                if !retry_policy.should_retry(work_order) {
                    tracing::warn!(
                        event = "ralph.work_order.retry_exhausted",
                        id = %work_order_id
                    );
                }
            }
        }

        // Save engine state
        engine.work_orders = queue.work_orders().to_vec();
        save_engine_state(&engine, &prd_path)?;

        tracing::info!(
            event = "ralph.engine.iteration_completed",
            iteration = engine.current_iteration
        );
    }

    // Check if max iterations reached
    if engine.current_iteration >= engine.max_iterations {
        return Err(Box::new(RalphError::MaxIterationsReached {
            max: engine.max_iterations,
        }));
    }

    tracing::info!(event = "ralph.engine.completed");
    Ok(())
}

/// Get Ralph engine status
pub fn get_ralph_status(prd_path: PathBuf) -> ShardsResult<EngineStatus> {
    let state_path = prd_path.join("ralph-state.json");
    let engine = load_engine_state(&state_path)?;

    let queue = WorkOrderQueue::new(vec![], &prd_path);

    Ok(EngineStatus {
        id: engine.id,
        iteration: engine.current_iteration,
        max_iterations: engine.max_iterations,
        stats: queue.stats(),
        started_at: engine.started_at,
    })
}

/// Stop Ralph engine
pub fn stop_ralph_engine(prd_path: PathBuf) -> ShardsResult<()> {
    tracing::info!(
        event = "ralph.engine.stop_initiated",
        prd_path = %prd_path.display()
    );

    // TODO: Implement graceful stop
    // - Stop any executing work orders
    // - Save state
    // - Cleanup resources

    Ok(())
}
