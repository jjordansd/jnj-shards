use serde::{Deserialize, Serialize};
use std::time::SystemTime;
use crate::health::types::HealthOutput;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringEvent {
    pub timestamp: SystemTime,
    pub event_type: EventType,
    pub data: EventData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventType {
    HealthUpdate,
    StatusChange,
    ShardCreated,
    ShardDestroyed,
    ProcessCrashed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventData {
    HealthSnapshot(HealthOutput),
    StatusChange {
        shard_id: String,
        old_status: String,
        new_status: String,
    },
    ShardLifecycle {
        shard_id: String,
        branch: String,
        agent: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    pub websocket_port: u16,
    pub update_interval_ms: u64,
    pub enable_alerts: bool,
    pub history_retention_hours: u32,
}

impl Default for MonitoringConfig {
    fn default() -> Self {
        Self {
            websocket_port: 8080,
            update_interval_ms: 1000,
            enable_alerts: true,
            history_retention_hours: 24,
        }
    }
}
