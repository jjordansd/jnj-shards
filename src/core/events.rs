use tracing::{error, info};

pub fn log_app_startup() {
    info!(
        event = "app.startup_completed",
        version = env!("CARGO_PKG_VERSION")
    );
}

pub fn log_app_shutdown() {
    info!(event = "app.shutdown_started");
}

pub fn log_app_error(error: &dyn std::error::Error) {
    error!(
        event = "app.error_occurred",
        error = %error,
        error_type = std::any::type_name_of_val(error)
    );
}

pub fn log_build_started(build_id: &str, session_id: &str, command: &str) {
    info!(
        event = "build.started",
        build_id = build_id,
        session_id = session_id,
        command = command,
        timestamp = chrono::Utc::now().to_rfc3339()
    );
}

pub fn log_build_completed(build_id: &str, session_id: &str, duration_ms: u64, exit_code: i32) {
    let status = if exit_code == 0 { "succeeded" } else { "failed" };
    info!(
        event = "build.completed",
        build_id = build_id,
        session_id = session_id,
        duration_ms = duration_ms,
        exit_code = exit_code,
        status = status
    );
}

pub fn log_build_failed(build_id: &str, session_id: &str, error: &str, exit_code: Option<i32>) {
    error!(
        event = "build.failed",
        build_id = build_id,
        session_id = session_id,
        error = error,
        exit_code = exit_code
    );
}

pub fn log_build_stage_timing(build_id: &str, stage: &str, duration_ms: u64) {
    info!(
        event = "build.stage_completed",
        build_id = build_id,
        stage = stage,
        duration_ms = duration_ms
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_events() {
        // Test that event functions don't panic
        log_app_startup();
        log_app_shutdown();

        let test_error = std::io::Error::new(std::io::ErrorKind::Other, "test");
        log_app_error(&test_error);
    }
}
