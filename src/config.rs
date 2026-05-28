use std::str::FromStr;
use std::time::Duration;

use anyhow::{Context, Result};
use cron::Schedule;
use serde_json::{Map, Value};

pub const DEFAULT_EVENT_KIND: &str = "cron.tick";
pub const DEFAULT_INTERVAL_SECONDS: u64 = 300;

pub const ENV_CRON_EXPRESSION: &str = "ANIMUS_CRON_EXPRESSION";
pub const ENV_INTERVAL_SECONDS: &str = "ANIMUS_CRON_INTERVAL_SECONDS";
pub const ENV_EVENT_KIND: &str = "ANIMUS_CRON_EVENT_KIND";
pub const ENV_PAYLOAD: &str = "ANIMUS_CRON_PAYLOAD";

#[derive(Debug, Clone)]
pub enum CronMode {
    Expression(Box<Schedule>),
    Interval(Duration),
}

#[derive(Debug, Clone)]
pub struct CronConfig {
    pub event_kind: String,
    pub mode: CronMode,
    pub payload: Map<String, Value>,
}

impl CronConfig {
    pub fn from_env() -> Result<Self> {
        let event_kind =
            std::env::var(ENV_EVENT_KIND).unwrap_or_else(|_| DEFAULT_EVENT_KIND.to_string());
        let payload = parse_payload(std::env::var(ENV_PAYLOAD).ok())?;

        if let Ok(raw) = std::env::var(ENV_CRON_EXPRESSION) {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                let schedule = Schedule::from_str(trimmed)
                    .with_context(|| format!("invalid {ENV_CRON_EXPRESSION}"))?;
                return Ok(Self {
                    event_kind,
                    mode: CronMode::Expression(Box::new(schedule)),
                    payload,
                });
            }
        }

        let interval_seconds = std::env::var(ENV_INTERVAL_SECONDS)
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(|raw| {
                raw.parse::<u64>()
                    .with_context(|| format!("invalid {ENV_INTERVAL_SECONDS}: {raw}"))
            })
            .transpose()?
            .unwrap_or(DEFAULT_INTERVAL_SECONDS);

        if interval_seconds == 0 {
            anyhow::bail!("{ENV_INTERVAL_SECONDS} must be greater than zero");
        }

        Ok(Self {
            event_kind,
            mode: CronMode::Interval(Duration::from_secs(interval_seconds)),
            payload,
        })
    }

    pub fn interval_for_tests(event_kind: impl Into<String>, seconds: u64) -> Self {
        Self {
            event_kind: event_kind.into(),
            mode: CronMode::Interval(Duration::from_secs(seconds)),
            payload: Map::new(),
        }
    }
}

fn parse_payload(raw: Option<String>) -> Result<Map<String, Value>> {
    let Some(raw) = raw else {
        return Ok(Map::new());
    };
    if raw.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str::<Value>(&raw)? {
        Value::Object(map) => Ok(map),
        _ => anyhow::bail!("{ENV_PAYLOAD} must be a JSON object"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_config_rejects_zero() {
        std::env::set_var(ENV_INTERVAL_SECONDS, "0");
        std::env::remove_var(ENV_CRON_EXPRESSION);
        let err = CronConfig::from_env().expect_err("zero interval is invalid");
        assert!(err.to_string().contains("greater than zero"));
        std::env::remove_var(ENV_INTERVAL_SECONDS);
    }

    #[test]
    fn payload_must_be_object() {
        let err = parse_payload(Some("[]".into())).expect_err("array payload rejected");
        assert!(err.to_string().contains("JSON object"));
    }
}
