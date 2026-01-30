use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::sync::{broadcast, RwLock};
use tokio::time::interval;
use tracing::{error, info, warn};

use crate::health;
use super::types::{EventData, EventType, MonitoringConfig, MonitoringEvent};
use super::websocket::WebSocketServer;

pub struct MonitoringService {
    config: MonitoringConfig,
    event_sender: broadcast::Sender<MonitoringEvent>,
    websocket_server: Option<WebSocketServer>,
    last_health_snapshot: Arc<RwLock<Option<health::types::HealthOutput>>>,
}

impl MonitoringService {
    pub fn new(config: MonitoringConfig) -> Self {
        let (event_sender, _) = broadcast::channel(1000);
        
        Self {
            config,
            event_sender,
            websocket_server: None,
            last_health_snapshot: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn start(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!(
            event = "core.monitoring.service_started",
            websocket_port = self.config.websocket_port,
            update_interval_ms = self.config.update_interval_ms
        );

        // Start WebSocket server
        let websocket_server = WebSocketServer::new(
            self.config.websocket_port,
            self.event_sender.clone(),
        );
        
        let _server_handle = websocket_server.start().await?;

        // Start health monitoring loop
        let event_sender = self.event_sender.clone();
        let last_snapshot = self.last_health_snapshot.clone();
        let update_interval = Duration::from_millis(self.config.update_interval_ms);
        let enable_alerts = self.config.enable_alerts;

        tokio::spawn(async move {
            let mut interval = interval(update_interval);
            
            loop {
                interval.tick().await;
                
                match health::handler::get_health_all_sessions() {
                    Ok(current_health) => {
                        // Check for status changes if alerts are enabled
                        if enable_alerts {
                            let last_snapshot_guard = last_snapshot.read().await;
                            if let Some(ref last_health) = *last_snapshot_guard {
                                Self::detect_status_changes(last_health, &current_health, &event_sender);
                            }
                        }

                        // Update last snapshot
                        {
                            let mut last_snapshot_guard = last_snapshot.write().await;
                            *last_snapshot_guard = Some(current_health.clone());
                        }

                        // Send health update event
                        let event = MonitoringEvent {
                            timestamp: SystemTime::now(),
                            event_type: EventType::HealthUpdate,
                            data: EventData::HealthSnapshot(current_health),
                        };

                        if let Err(e) = event_sender.send(event) {
                            warn!(
                                event = "core.monitoring.event_send_failed",
                                error = %e
                            );
                        }
                    }
                    Err(e) => {
                        error!(
                            event = "core.monitoring.health_check_failed",
                            error = %e
                        );
                    }
                }
            }
        });

        Ok(())
    }

    pub fn subscribe(&self) -> broadcast::Receiver<MonitoringEvent> {
        self.event_sender.subscribe()
    }

    pub fn send_event(&self, event: MonitoringEvent) {
        if let Err(e) = self.event_sender.send(event) {
            warn!(
                event = "core.monitoring.custom_event_send_failed",
                error = %e
            );
        }
    }

    fn detect_status_changes(
        last_health: &health::types::HealthOutput,
        current_health: &health::types::HealthOutput,
        event_sender: &broadcast::Sender<MonitoringEvent>,
    ) {
        use std::collections::HashMap;

        // Create maps for quick lookup
        let last_shards: HashMap<String, &health::types::ShardHealth> = last_health
            .shards
            .iter()
            .map(|s| (s.session_id.clone(), s))
            .collect();

        let current_shards: HashMap<String, &health::types::ShardHealth> = current_health
            .shards
            .iter()
            .map(|s| (s.session_id.clone(), s))
            .collect();

        // Check for status changes
        for (session_id, current_shard) in &current_shards {
            if let Some(last_shard) = last_shards.get(session_id) {
                let old_status = format!("{:?}", last_shard.metrics.status);
                let new_status = format!("{:?}", current_shard.metrics.status);
                
                if old_status != new_status {
                    info!(
                        event = "core.monitoring.status_change_detected",
                        session_id = session_id,
                        old_status = old_status,
                        new_status = new_status
                    );

                    let event = MonitoringEvent {
                        timestamp: SystemTime::now(),
                        event_type: EventType::StatusChange,
                        data: EventData::StatusChange {
                            shard_id: session_id.clone(),
                            old_status,
                            new_status,
                        },
                    };

                    if let Err(e) = event_sender.send(event) {
                        warn!(
                            event = "core.monitoring.status_change_event_failed",
                            error = %e
                        );
                    }
                }
            }
        }

        // Check for new shards
        for (session_id, current_shard) in &current_shards {
            if !last_shards.contains_key(session_id) {
                info!(
                    event = "core.monitoring.shard_created_detected",
                    session_id = session_id,
                    branch = current_shard.branch
                );

                let event = MonitoringEvent {
                    timestamp: SystemTime::now(),
                    event_type: EventType::ShardCreated,
                    data: EventData::ShardLifecycle {
                        shard_id: session_id.clone(),
                        branch: current_shard.branch.clone(),
                        agent: current_shard.agent.clone(),
                    },
                };

                if let Err(e) = event_sender.send(event) {
                    warn!(
                        event = "core.monitoring.shard_created_event_failed",
                        error = %e
                    );
                }
            }
        }

        // Check for destroyed shards
        for (session_id, last_shard) in &last_shards {
            if !current_shards.contains_key(session_id) {
                info!(
                    event = "core.monitoring.shard_destroyed_detected",
                    session_id = session_id,
                    branch = last_shard.branch
                );

                let event = MonitoringEvent {
                    timestamp: SystemTime::now(),
                    event_type: EventType::ShardDestroyed,
                    data: EventData::ShardLifecycle {
                        shard_id: session_id.clone(),
                        branch: last_shard.branch.clone(),
                        agent: last_shard.agent.clone(),
                    },
                };

                if let Err(e) = event_sender.send(event) {
                    warn!(
                        event = "core.monitoring.shard_destroyed_event_failed",
                        error = %e
                    );
                }
            }
        }
    }
}
