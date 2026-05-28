use animus_plugin_protocol::{HealthCheckResult, HealthStatus};
use animus_trigger_protocol::{
    BackendError, TriggerBackend, TriggerEvent, TriggerSchema, TriggerStream,
};
use async_trait::async_trait;
use chrono::Utc;
use serde_json::{Map, Value};
use tokio::time::{sleep, Duration};

use crate::config::{CronConfig, CronMode};

pub struct CronBackend {
    config: CronConfig,
}

impl CronBackend {
    pub fn new(config: CronConfig) -> Self {
        Self { config }
    }

    fn build_event(event_kind: &str, base_payload: &Map<String, Value>) -> TriggerEvent {
        let now = Utc::now();
        let mut payload = base_payload.clone();
        payload.insert("fired_at".to_string(), Value::String(now.to_rfc3339()));

        TriggerEvent {
            id: format!(
                "{}:{}",
                event_kind,
                now.timestamp_nanos_opt().unwrap_or_default()
            ),
            occurred_at: now,
            kind: event_kind.to_string(),
            payload: Value::Object(payload),
            subject_id: None,
            action_hint: None,
        }
    }
}

#[async_trait]
impl TriggerBackend for CronBackend {
    fn schema(&self) -> TriggerSchema {
        TriggerSchema {
            kinds: vec![self.config.event_kind.clone()],
            supports_resume: false,
            supports_dedup: true,
            supports_ack: false,
        }
    }

    async fn watch(&self) -> Result<TriggerStream, BackendError> {
        let config = self.config.clone();
        let stream = async_stream::try_stream! {
            match config.mode {
                CronMode::Interval(interval) => loop {
                    sleep(interval).await;
                    yield Self::build_event(&config.event_kind, &config.payload);
                },
                CronMode::Expression(schedule) => loop {
                    let now = Utc::now();
                    let Some(next) = schedule.upcoming(Utc).next() else {
                        break;
                    };
                    let sleep_for = next
                        .signed_duration_since(now)
                        .to_std()
                        .unwrap_or_else(|_| Duration::from_secs(0));
                    sleep(sleep_for).await;
                    yield Self::build_event(&config.event_kind, &config.payload);
                },
            }
        };
        Ok(Box::pin(stream))
    }

    async fn health(&self) -> Result<HealthCheckResult, BackendError> {
        Ok(HealthCheckResult {
            status: HealthStatus::Healthy,
            uptime_ms: None,
            memory_usage_bytes: None,
            last_error: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_uses_configured_kind() {
        let backend = CronBackend::new(CronConfig::interval_for_tests("cron.hourly", 60));
        let schema = backend.schema();
        assert_eq!(schema.kinds, vec!["cron.hourly"]);
        assert!(schema.supports_dedup);
        assert!(!schema.supports_ack);
    }

    #[test]
    fn event_contains_payload_and_kind() {
        let mut payload = Map::new();
        payload.insert("workflow".into(), Value::String("nightly".into()));
        let event = CronBackend::build_event("cron.nightly", &payload);
        assert_eq!(event.kind, "cron.nightly");
        assert_eq!(event.payload["workflow"], "nightly");
        assert!(event.payload.get("fired_at").is_some());
    }
}
