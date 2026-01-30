use std::collections::HashMap;
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tokio_tungstenite::{accept_async, tungstenite::Message};
use futures_util::{SinkExt, StreamExt};
use tracing::{error, info, warn};
use uuid::Uuid;

use super::types::MonitoringEvent;

pub struct WebSocketServer {
    port: u16,
    event_receiver: broadcast::Sender<MonitoringEvent>,
    clients: Arc<tokio::sync::RwLock<HashMap<String, tokio::sync::mpsc::UnboundedSender<Message>>>>,
}

impl WebSocketServer {
    pub fn new(port: u16, event_sender: broadcast::Sender<MonitoringEvent>) -> Self {
        Self {
            port,
            event_receiver: event_sender,
            clients: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        }
    }

    pub async fn start(self) -> Result<tokio::task::JoinHandle<()>, Box<dyn std::error::Error + Send + Sync>> {
        let addr = format!("127.0.0.1:{}", self.port);
        let listener = TcpListener::bind(&addr).await?;
        
        info!(
            event = "core.monitoring.websocket_server_started",
            address = addr
        );

        let clients = self.clients.clone();
        let event_receiver = self.event_receiver.clone();

        // Spawn event broadcaster
        let broadcast_clients = clients.clone();
        let mut event_rx = event_receiver.subscribe();
        tokio::spawn(async move {
            while let Ok(event) = event_rx.recv().await {
                let message = match serde_json::to_string(&event) {
                    Ok(json) => Message::Text(json),
                    Err(e) => {
                        error!(
                            event = "core.monitoring.event_serialization_failed",
                            error = %e
                        );
                        continue;
                    }
                };

                let clients_guard = broadcast_clients.read().await;
                let mut disconnected_clients = Vec::new();

                for (client_id, sender) in clients_guard.iter() {
                    if let Err(_) = sender.send(message.clone()) {
                        disconnected_clients.push(client_id.clone());
                    }
                }

                drop(clients_guard);

                // Clean up disconnected clients
                if !disconnected_clients.is_empty() {
                    let mut clients_guard = broadcast_clients.write().await;
                    for client_id in disconnected_clients {
                        clients_guard.remove(&client_id);
                        info!(
                            event = "core.monitoring.client_disconnected",
                            client_id = client_id
                        );
                    }
                }
            }
        });

        // Spawn connection handler
        let handle = tokio::spawn(async move {
            while let Ok((stream, addr)) = listener.accept().await {
                let clients = clients.clone();
                tokio::spawn(Self::handle_connection(stream, addr.to_string(), clients));
            }
        });

        Ok(handle)
    }

    async fn handle_connection(
        stream: TcpStream,
        addr: String,
        clients: Arc<tokio::sync::RwLock<HashMap<String, tokio::sync::mpsc::UnboundedSender<Message>>>>,
    ) {
        let client_id = Uuid::new_v4().to_string();
        
        info!(
            event = "core.monitoring.client_connected",
            client_id = client_id,
            address = addr
        );

        let ws_stream = match accept_async(stream).await {
            Ok(ws) => ws,
            Err(e) => {
                error!(
                    event = "core.monitoring.websocket_handshake_failed",
                    client_id = client_id,
                    error = %e
                );
                return;
            }
        };

        let (ws_sender, mut ws_receiver) = ws_stream.split();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();

        // Register client
        {
            let mut clients_guard = clients.write().await;
            clients_guard.insert(client_id.clone(), tx);
        }

        // Spawn message sender task
        let client_id_clone = client_id.clone();
        let mut ws_sender_clone = ws_sender;
        let sender_task = tokio::spawn(async move {
            while let Some(message) = rx.recv().await {
                if let Err(e) = ws_sender_clone.send(message).await {
                    warn!(
                        event = "core.monitoring.message_send_failed",
                        client_id = client_id_clone,
                        error = %e
                    );
                    break;
                }
            }
        });

        // Handle incoming messages (ping/pong, etc.)
        let client_id_clone = client_id.clone();
        let receiver_task = tokio::spawn(async move {
            while let Some(msg) = ws_receiver.next().await {
                match msg {
                    Ok(Message::Close(_)) => {
                        info!(
                            event = "core.monitoring.client_close_received",
                            client_id = client_id_clone
                        );
                        break;
                    }
                    Err(e) => {
                        warn!(
                            event = "core.monitoring.websocket_error",
                            client_id = client_id_clone,
                            error = %e
                        );
                        break;
                    }
                    _ => {} // Ignore other message types
                }
            }
        });

        // Wait for either task to complete
        tokio::select! {
            _ = sender_task => {},
            _ = receiver_task => {},
        }

        // Clean up client
        {
            let mut clients_guard = clients.write().await;
            clients_guard.remove(&client_id);
        }

        info!(
            event = "core.monitoring.client_cleanup_completed",
            client_id = client_id
        );
    }
}
