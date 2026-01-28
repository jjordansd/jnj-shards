use crate::ralph::errors::RalphError;
use crate::ralph::types::{RalphEngine, WorkOrder, PRD};
use std::fs;
use std::path::Path;

/// Save Ralph engine state to disk
///
/// Uses atomic write pattern with tempfile for safety
pub fn save_engine_state(engine: &RalphEngine, state_dir: &Path) -> Result<(), RalphError> {
    fs::create_dir_all(state_dir)?;

    let state_path = state_dir.join("ralph-state.json");
    let json = serde_json::to_string_pretty(engine)?;

    // Atomic write using temp file
    let temp_path = state_dir.join("ralph-state.json.tmp");
    fs::write(&temp_path, json)?;
    fs::rename(temp_path, state_path)?;

    tracing::info!(
        event = "ralph.state.save_completed",
        engine_id = %engine.id,
        iteration = engine.current_iteration
    );

    Ok(())
}

/// Load Ralph engine state from disk
pub fn load_engine_state(state_path: &Path) -> Result<RalphEngine, RalphError> {
    if !state_path.exists() {
        return Err(RalphError::PrdNotFound {
            path: state_path.display().to_string(),
        });
    }

    let json = fs::read_to_string(state_path)?;
    let engine: RalphEngine = serde_json::from_str(&json)?;

    tracing::info!(
        event = "ralph.state.load_completed",
        engine_id = %engine.id
    );

    Ok(engine)
}

/// Update prd.json with work order results
pub fn update_prd_json(prd_path: &Path, work_order: &WorkOrder) -> Result<(), RalphError> {
    let prd_json_path = prd_path.join("prd.json");
    let json = fs::read_to_string(&prd_json_path)?;
    let mut prd: PRD = serde_json::from_str(&json)?;

    // Update the corresponding user story
    for story in &mut prd.user_stories {
        if story.id == work_order.id {
            story.passes = matches!(work_order.status, crate::ralph::types::WorkOrderStatus::Completed { .. });
            story.notes = work_order.notes.clone();
            break;
        }
    }

    // Write back atomically
    let json = serde_json::to_string_pretty(&prd)?;
    let temp_path = prd_path.join("prd.json.tmp");
    fs::write(&temp_path, json)?;
    fs::rename(temp_path, prd_json_path)?;

    Ok(())
}

/// Append work order progress to progress.txt
pub fn append_progress(
    prd_path: &Path,
    work_order: &WorkOrder,
    learnings: &str,
) -> Result<(), RalphError> {
    let progress_path = prd_path.join("progress.txt");

    let timestamp = chrono::Utc::now().to_rfc3339();
    let entry = format!(
        "\n## [{}] - {}: {}\n\nStatus: {}\n\nLearnings:\n{}\n\n---\n",
        timestamp, work_order.id, work_order.title, work_order.status, learnings
    );

    // Append to file
    let mut content = if progress_path.exists() {
        fs::read_to_string(&progress_path)?
    } else {
        String::new()
    };

    content.push_str(&entry);
    fs::write(progress_path, content)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ralph::types::{RalphConfig, UserStory};
    use std::path::PathBuf;
    use tempfile::tempdir;

    #[test]
    fn test_save_and_load_engine_state() {
        let temp_dir = tempdir().unwrap();
        let prd = PRD {
            project: "Test".to_string(),
            branch_name: "test".to_string(),
            description: "Test PRD".to_string(),
            user_stories: vec![],
        };

        let engine = RalphEngine::new(
            temp_dir.path().to_path_buf(),
            prd,
            RalphConfig::default(),
        );

        // Save
        assert!(save_engine_state(&engine, temp_dir.path()).is_ok());

        // Load
        let loaded = load_engine_state(&temp_dir.path().join("ralph-state.json")).unwrap();
        assert_eq!(loaded.id, engine.id);
        assert_eq!(loaded.current_iteration, engine.current_iteration);
    }

    #[test]
    fn test_append_progress() {
        let temp_dir = tempdir().unwrap();
        let story = UserStory {
            id: "US-001".to_string(),
            title: "Test".to_string(),
            description: "Test".to_string(),
            acceptance_criteria: vec![],
            technical_notes: "".to_string(),
            depends_on: vec![],
            priority: 1,
            passes: false,
            notes: "".to_string(),
        };

        let work_order = WorkOrder::from_user_story(story, &temp_dir.path().to_path_buf());

        assert!(append_progress(temp_dir.path(), &work_order, "Test learnings").is_ok());

        let progress_content = fs::read_to_string(temp_dir.path().join("progress.txt")).unwrap();
        assert!(progress_content.contains("US-001"));
        assert!(progress_content.contains("Test learnings"));
    }
}
