use std::fs;
use std::path::Path;
use serde_json;
use csv::Writer;
use tracing::info;

use crate::health::{self, storage};
use super::errors::HealthError;

#[derive(Debug, Clone)]
pub enum ExportFormat {
    Json,
    Csv,
}

impl std::str::FromStr for ExportFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "json" => Ok(ExportFormat::Json),
            "csv" => Ok(ExportFormat::Csv),
            _ => Err(format!("Unsupported export format: {}", s)),
        }
    }
}

pub fn export_current_health(
    output_path: &Path,
    format: ExportFormat,
) -> Result<(), HealthError> {
    info!(
        event = "core.health.export_current_started",
        output_path = ?output_path,
        format = ?format
    );

    let health_output = health::handler::get_health_all_sessions()?;

    match format {
        ExportFormat::Json => export_current_as_json(&health_output, output_path)?,
        ExportFormat::Csv => export_current_as_csv(&health_output, output_path)?,
    }

    info!(
        event = "core.health.export_current_completed",
        output_path = ?output_path,
        shard_count = health_output.total_count
    );

    Ok(())
}

pub fn export_health_history(
    output_path: &Path,
    format: ExportFormat,
    days: u64,
) -> Result<(), HealthError> {
    info!(
        event = "core.health.export_history_started",
        output_path = ?output_path,
        format = ?format,
        days = days
    );

    let history = storage::load_history(days)
        .map_err(|e| HealthError::IoError { source: e })?;

    match format {
        ExportFormat::Json => export_history_as_json(&history, output_path)?,
        ExportFormat::Csv => export_history_as_csv(&history, output_path)?,
    }

    info!(
        event = "core.health.export_history_completed",
        output_path = ?output_path,
        snapshot_count = history.len()
    );

    Ok(())
}

fn export_current_as_json(
    health_output: &health::types::HealthOutput,
    output_path: &Path,
) -> Result<(), HealthError> {
    let json_data = serde_json::to_string_pretty(health_output)
        .map_err(|e| HealthError::MonitoringError { 
            message: format!("Failed to serialize health data: {}", e) 
        })?;

    fs::write(output_path, json_data)
        .map_err(|e| HealthError::IoError { source: e })?;

    Ok(())
}

fn export_current_as_csv(
    health_output: &health::types::HealthOutput,
    output_path: &Path,
) -> Result<(), HealthError> {
    let mut writer = Writer::from_path(output_path)
        .map_err(|e| HealthError::MonitoringError { 
            message: format!("Failed to create CSV writer: {}", e) 
        })?;

    // Write header
    writer.write_record(&[
        "session_id",
        "project_id", 
        "branch",
        "agent",
        "worktree_path",
        "created_at",
        "status",
        "cpu_usage_percent",
        "memory_usage_mb",
        "process_status",
        "last_activity",
    ]).map_err(|e| HealthError::MonitoringError { 
        message: format!("Failed to write CSV header: {}", e) 
    })?;

    // Write shard data
    for shard in &health_output.shards {
        writer.write_record(&[
            &shard.session_id,
            &shard.project_id,
            &shard.branch,
            &shard.agent,
            &shard.worktree_path,
            &shard.created_at,
            &format!("{:?}", shard.metrics.status),
            &shard.metrics.cpu_usage_percent.map(|f| f.to_string()).unwrap_or_default(),
            &shard.metrics.memory_usage_mb.map(|u| u.to_string()).unwrap_or_default(),
            &shard.metrics.process_status,
            &shard.metrics.last_activity.as_deref().unwrap_or("").to_string(),
        ]).map_err(|e| HealthError::MonitoringError { 
            message: format!("Failed to write CSV record: {}", e) 
        })?;
    }

    writer.flush()
        .map_err(|e| HealthError::MonitoringError { 
            message: format!("Failed to flush CSV writer: {}", e) 
        })?;

    Ok(())
}

fn export_history_as_json(
    history: &[storage::HealthSnapshot],
    output_path: &Path,
) -> Result<(), HealthError> {
    let json_data = serde_json::to_string_pretty(history)
        .map_err(|e| HealthError::MonitoringError { 
            message: format!("Failed to serialize history data: {}", e) 
        })?;

    fs::write(output_path, json_data)
        .map_err(|e| HealthError::IoError { source: e })?;

    Ok(())
}

fn export_history_as_csv(
    history: &[storage::HealthSnapshot],
    output_path: &Path,
) -> Result<(), HealthError> {
    let mut writer = Writer::from_path(output_path)
        .map_err(|e| HealthError::MonitoringError { 
            message: format!("Failed to create CSV writer: {}", e) 
        })?;

    // Write header
    writer.write_record(&[
        "timestamp",
        "total_shards",
        "working",
        "idle", 
        "stuck",
        "crashed",
        "avg_cpu_percent",
        "total_memory_mb",
    ]).map_err(|e| HealthError::MonitoringError { 
        message: format!("Failed to write CSV header: {}", e) 
    })?;

    // Write history data
    for snapshot in history {
        writer.write_record(&[
            &snapshot.timestamp.to_rfc3339(),
            &snapshot.total_shards.to_string(),
            &snapshot.working.to_string(),
            &snapshot.idle.to_string(),
            &snapshot.stuck.to_string(),
            &snapshot.crashed.to_string(),
            &snapshot.avg_cpu_percent.map(|f| f.to_string()).unwrap_or_default(),
            &snapshot.total_memory_mb.map(|u| u.to_string()).unwrap_or_default(),
        ]).map_err(|e| HealthError::MonitoringError { 
            message: format!("Failed to write CSV record: {}", e) 
        })?;
    }

    writer.flush()
        .map_err(|e| HealthError::MonitoringError { 
            message: format!("Failed to flush CSV writer: {}", e) 
        })?;

    Ok(())
}
