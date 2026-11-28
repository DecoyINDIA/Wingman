//! Policies are deterministic and do not accept model-provided authority.
use crate::{CoreError, Result, Settings};
use jiff::{Timestamp, tz::TimeZone};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Autonomy {
    Manual,
    Supervised,
    Autonomous,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    Read,
    Write,
    Sensitive,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub risk: Risk,
    pub environment: String,
    pub max_duration_seconds: u32,
    pub retry_safe: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Grant {
    pub tool: String,
    pub principal: String,
    pub workflow: String,
    pub arguments_digest: String,
    pub expires_at: i64,
    pub permission_version: u64,
    pub approved: bool,
}

/// JSON object keys are recursively canonicalized, so key ordering does not change an approval.
pub fn argument_digest(value: &serde_json::Value) -> String {
    fn canonical(value: &serde_json::Value) -> serde_json::Value {
        match value {
            serde_json::Value::Object(map) => {
                let mut keys: Vec<_> = map.keys().collect();
                keys.sort();
                let mut result = serde_json::Map::new();
                for key in keys {
                    result.insert(key.clone(), canonical(&map[key]));
                }
                serde_json::Value::Object(result)
            }
            serde_json::Value::Array(values) => {
                serde_json::Value::Array(values.iter().map(canonical).collect())
            }
            _ => value.clone(),
        }
    }
    format!(
        "{:x}",
        Sha256::digest(canonical(value).to_string().as_bytes())
    )
}

pub struct Authorization<'a> {
    pub principal: &'a str,
    pub workflow: &'a str,
    pub environment: &'a str,
    pub arguments: &'a serde_json::Value,
    pub permission_version: u64,
    pub now: i64,
    pub stopped: bool,
}

pub fn authorize(
    spec: &ToolSpec,
    grant: Option<&Grant>,
    context: &Authorization<'_>,
) -> Result<()> {
    if context.stopped {
        return Err(CoreError::Denied("Emergency stop is active".into()));
    }
    if spec.environment != context.environment || spec.max_duration_seconds == 0 {
        return Err(CoreError::Denied(
            "Tool cannot run in this environment".into(),
        ));
    }
    let grant = grant.ok_or_else(|| CoreError::Denied("An explicit grant is required".into()))?;
    if !grant.approved
        || grant.tool != spec.name
        || grant.principal != context.principal
        || grant.workflow != context.workflow
        || grant.expires_at <= context.now
        || grant.permission_version != context.permission_version
        || grant.arguments_digest != argument_digest(context.arguments)
    {
        return Err(CoreError::Denied(
            "The approval is missing, expired, revoked, or does not match this action".into(),
        ));
    }
    Ok(())
}

pub fn notification_reason(
    settings: &Settings,
    at: i64,
    already_today: u32,
    duplicate: bool,
) -> Result<&'static str> {
    if !settings.proactive_enabled {
        return Ok("disabled");
    }
    if settings.paused_until.is_some_and(|until| until > at) {
        return Ok("paused");
    }
    if duplicate {
        return Ok("duplicate");
    }
    if already_today >= settings.daily_notification_limit {
        return Ok("daily_limit");
    }
    let timezone = TimeZone::get(&settings.timezone)
        .map_err(|_| CoreError::Invalid("Unknown time zone".into()))?;
    let local = Timestamp::from_second(at)
        .map_err(|_| CoreError::Invalid("Invalid timestamp".into()))?
        .to_zoned_datetime(timezone);
    let hour = local.hour() as u8;
    let (start, end) = (settings.quiet_start_hour, settings.quiet_end_hour);
    let quiet = if start == end {
        false
    } else if start < end {
        hour >= start && hour < end
    } else {
        hour >= start || hour < end
    };
    if quiet {
        Ok("quiet_hours")
    } else {
        Ok("eligible")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExecutionBudget {
    pub max_steps: u32,
    pub max_tool_calls: u32,
    pub max_tokens: u64,
    pub deadline: i64,
}

impl ExecutionBudget {
    /// Validate projected counters including the action about to execute; equality is within budget.
    pub fn check(&self, steps: u32, tools: u32, tokens: u64, at: i64) -> Result<()> {
        if steps > self.max_steps
            || tools > self.max_tool_calls
            || tokens > self.max_tokens
            || at >= self.deadline
        {
            Err(CoreError::Limit)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn approval_is_bound_to_args_version_principal_and_expiry() {
        let spec = ToolSpec {
            name: "email.send".into(),
            risk: Risk::Sensitive,
            environment: "cloud".into(),
            max_duration_seconds: 30,
            retry_safe: false,
        };
        let args = json!({"to":"user@example.invalid","body":"reviewed"});
        let grant = Grant {
            tool: spec.name.clone(),
            principal: "owner".into(),
            workflow: "w1".into(),
            arguments_digest: argument_digest(&args),
            expires_at: 200,
            permission_version: 2,
            approved: true,
        };
        let mut context = Authorization {
            principal: "owner",
            workflow: "w1",
            environment: "cloud",
            arguments: &args,
            permission_version: 2,
            now: 100,
            stopped: false,
        };
        assert!(authorize(&spec, Some(&grant), &context).is_ok());
        context.permission_version = 3;
        assert!(authorize(&spec, Some(&grant), &context).is_err());
        context.permission_version = 2;
        context.principal = "other";
        assert!(authorize(&spec, Some(&grant), &context).is_err());
        context.principal = "owner";
        context.now = 200;
        assert!(authorize(&spec, Some(&grant), &context).is_err());
        assert!(authorize(&spec, None, &context).is_err());
    }

    #[test]
    fn canonical_approval_rejects_changed_nested_payload() {
        assert_eq!(
            argument_digest(&json!({"a":1,"b":{"c":2,"d":3}})),
            argument_digest(&json!({"b":{"d":3,"c":2},"a":1}))
        );
        assert_ne!(
            argument_digest(&json!({"a":1})),
            argument_digest(&json!({"a":2}))
        );
    }

    #[test]
    fn notification_caps_and_midnight_quiet_hours() {
        let settings = Settings {
            proactive_enabled: true,
            ..Settings::default()
        };
        let noon = "2026-11-28T12:00:00Z"
            .parse::<Timestamp>()
            .unwrap()
            .as_second();
        assert_eq!(
            notification_reason(&settings, noon, 0, false).unwrap(),
            "eligible"
        );
        assert_eq!(
            notification_reason(&settings, noon, 3, false).unwrap(),
            "daily_limit"
        );
        assert_eq!(
            notification_reason(&settings, noon, 0, true).unwrap(),
            "duplicate"
        );
        assert_eq!(
            notification_reason(&settings, noon + 11 * 3600, 0, false).unwrap(),
            "quiet_hours"
        );
        assert_eq!(
            notification_reason(&settings, noon - 10 * 3600, 0, false).unwrap(),
            "quiet_hours"
        );
    }
}
