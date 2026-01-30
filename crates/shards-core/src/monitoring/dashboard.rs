use std::io::{self, Write};
use std::time::Duration;
use tokio::time::interval;
use tracing::info;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};

use crate::health;
use crate::monitoring::{MonitoringService, MonitoringConfig};

pub struct MonitoringDashboard {
    monitoring_service: MonitoringService,
    refresh_interval: Duration,
}

impl MonitoringDashboard {
    pub fn new() -> Self {
        let config = MonitoringConfig::default();
        let monitoring_service = MonitoringService::new(config);
        
        Self {
            monitoring_service,
            refresh_interval: Duration::from_secs(2),
        }
    }

    pub async fn run(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!(event = "core.monitoring.dashboard_started");

        // Enable raw mode for terminal
        terminal::enable_raw_mode()?;
        execute!(io::stdout(), terminal::EnterAlternateScreen)?;

        let result = self.run_dashboard_loop().await;

        // Cleanup terminal
        execute!(io::stdout(), terminal::LeaveAlternateScreen)?;
        terminal::disable_raw_mode()?;

        result
    }

    async fn run_dashboard_loop(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut interval = interval(self.refresh_interval);
        let mut event_receiver = self.monitoring_service.subscribe();

        loop {
            tokio::select! {
                // Handle keyboard input
                _ = self.handle_input() => {
                    break;
                }
                
                // Periodic refresh
                _ = interval.tick() => {
                    self.refresh_display().await?;
                }
                
                // Handle monitoring events
                Ok(monitoring_event) = event_receiver.recv() => {
                    self.handle_monitoring_event(monitoring_event).await?;
                }
            }
        }

        Ok(())
    }

    async fn handle_input(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(KeyEvent { code, .. }) = event::read()? {
                match code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        return Ok(());
                    }
                    KeyCode::Char('r') => {
                        self.refresh_display().await?;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    async fn refresh_display(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        execute!(io::stdout(), Clear(ClearType::All), cursor::MoveTo(0, 0))?;

        // Header
        execute!(
            io::stdout(),
            SetForegroundColor(Color::Cyan),
            Print("🔍 Shards Monitoring Dashboard\n"),
            ResetColor,
            Print("Press 'q' to quit, 'r' to refresh\n\n")
        )?;

        // Get current health status
        match health::handler::get_health_all_sessions() {
            Ok(health_output) => {
                self.display_health_summary(&health_output)?;
                self.display_shard_details(&health_output)?;
            }
            Err(e) => {
                execute!(
                    io::stdout(),
                    SetForegroundColor(Color::Red),
                    Print(format!("Error getting health status: {}\n", e)),
                    ResetColor
                )?;
            }
        }

        io::stdout().flush()?;
        Ok(())
    }

    fn display_health_summary(&self, health: &health::types::HealthOutput) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        execute!(
            io::stdout(),
            SetForegroundColor(Color::Yellow),
            Print("📊 Summary\n"),
            ResetColor,
            Print(format!("Total Shards: {}\n", health.total_count)),
            SetForegroundColor(Color::Green),
            Print(format!("Working: {}\n", health.working_count)),
            ResetColor,
            SetForegroundColor(Color::Blue),
            Print(format!("Idle: {}\n", health.idle_count)),
            ResetColor,
            SetForegroundColor(Color::Yellow),
            Print(format!("Stuck: {}\n", health.stuck_count)),
            ResetColor,
            SetForegroundColor(Color::Red),
            Print(format!("Crashed: {}\n\n", health.crashed_count)),
            ResetColor
        )?;

        Ok(())
    }

    fn display_shard_details(&self, health: &health::types::HealthOutput) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        execute!(
            io::stdout(),
            SetForegroundColor(Color::Yellow),
            Print("🔧 Shard Details\n"),
            ResetColor
        )?;

        if health.shards.is_empty() {
            execute!(io::stdout(), Print("No active shards\n"))?;
            return Ok(());
        }

        // Table header
        execute!(
            io::stdout(),
            Print(format!(
                "{:<20} {:<15} {:<10} {:<8} {:<10} {:<12}\n",
                "Branch", "Agent", "Status", "CPU%", "Memory MB", "Last Activity"
            ))
        )?;

        execute!(io::stdout(), Print("─".repeat(80)), Print("\n"))?;

        // Shard rows
        for shard in &health.shards {
            let status_color = match shard.metrics.status {
                health::types::HealthStatus::Working => Color::Green,
                health::types::HealthStatus::Idle => Color::Blue,
                health::types::HealthStatus::Stuck => Color::Yellow,
                health::types::HealthStatus::Crashed => Color::Red,
                health::types::HealthStatus::Unknown => Color::Grey,
            };

            let cpu_str = shard.metrics.cpu_usage_percent
                .map(|cpu| format!("{:.1}", cpu))
                .unwrap_or_else(|| "N/A".to_string());

            let memory_str = shard.metrics.memory_usage_mb
                .map(|mem| mem.to_string())
                .unwrap_or_else(|| "N/A".to_string());

            let last_activity = shard.metrics.last_activity
                .as_deref()
                .unwrap_or("Unknown");

            execute!(
                io::stdout(),
                Print(format!("{:<20} ", shard.branch.chars().take(19).collect::<String>())),
                Print(format!("{:<15} ", shard.agent.chars().take(14).collect::<String>())),
                SetForegroundColor(status_color),
                Print(format!("{:<10} ", shard.metrics.status_icon)),
                ResetColor,
                Print(format!("{:<8} ", cpu_str)),
                Print(format!("{:<10} ", memory_str)),
                Print(format!("{:<12}\n", last_activity.chars().take(11).collect::<String>()))
            )?;
        }

        Ok(())
    }

    async fn handle_monitoring_event(&self, event: crate::monitoring::types::MonitoringEvent) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use crate::monitoring::types::{EventType, EventData};

        match event.event_type {
            EventType::StatusChange => {
                if let EventData::StatusChange { shard_id, old_status, new_status } = event.data {
                    execute!(
                        io::stdout(),
                        cursor::MoveTo(0, 25),
                        SetForegroundColor(Color::Magenta),
                        Print(format!("🔄 Status Change: {} {} → {}\n", shard_id, old_status, new_status)),
                        ResetColor
                    )?;
                    io::stdout().flush()?;
                }
            }
            EventType::ShardCreated => {
                if let EventData::ShardLifecycle { shard_id, branch, agent } = event.data {
                    execute!(
                        io::stdout(),
                        cursor::MoveTo(0, 26),
                        SetForegroundColor(Color::Green),
                        Print(format!("✨ Shard Created: {} ({}:{})\n", shard_id, branch, agent)),
                        ResetColor
                    )?;
                    io::stdout().flush()?;
                }
            }
            EventType::ShardDestroyed => {
                if let EventData::ShardLifecycle { shard_id, branch, agent } = event.data {
                    execute!(
                        io::stdout(),
                        cursor::MoveTo(0, 27),
                        SetForegroundColor(Color::Red),
                        Print(format!("🗑️  Shard Destroyed: {} ({}:{})\n", shard_id, branch, agent)),
                        ResetColor
                    )?;
                    io::stdout().flush()?;
                }
            }
            _ => {}
        }

        Ok(())
    }
}
