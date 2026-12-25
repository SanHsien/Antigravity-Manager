//! Reads the grouped quota from the official Antigravity app running on this machine.
//!
//! Since 2026-12-21 `retrieveUserQuotaSummary` omits the "Gemini Models" group for paid accounts
//! when the caller is not the official app. The local language server returns it, so the missing
//! group is taken from there. It only covers the account that is signed in to the app.
//! Loopback only; the CSRF token is never logged.

use crate::models::quota::{QuotaBucket, QuotaGroup};
use serde_json::Value;
use std::time::Duration;

const SERVICE: &str = "exa.language_server_pb.LanguageServerService";

fn is_gemini(group: &QuotaGroup) -> bool {
    group.display_name.to_lowercase().contains("gemini")
}

/// Parses `groups` as sent by both the cloud API and the language server (proto3 JSON).
pub(crate) fn parse_groups(summary: &Value, observed_at: i64) -> Vec<QuotaGroup> {
    let text = |v: &Value, key: &str| v[key].as_str().unwrap_or_default().to_string();
    let optional = |v: &Value, key: &str| v[key].as_str().map(str::to_string);
    summary["groups"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|g| QuotaGroup {
            display_name: text(g, "displayName"),
            description: optional(g, "description"),
            buckets: g["buckets"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|b| {
                    let (bucket_id, window) = (text(b, "bucketId"), text(b, "window"));
                    // proto3 JSON leaves out a zero, so a named bucket without a value is empty.
                    let remaining_fraction = match b["remainingFraction"].as_f64() {
                        Some(value) => value.clamp(0.0, 1.0),
                        None if !bucket_id.is_empty() && !window.is_empty() => 0.0,
                        None => return None,
                    };
                    Some(QuotaBucket {
                        bucket_id,
                        window,
                        remaining_fraction,
                        reset_time: text(b, "resetTime"),
                        observed_at: Some(observed_at),
                        cycle_start: None,
                        cycle_tokens: None,
                        display_name: optional(b, "displayName"),
                        description: optional(b, "description"),
                    })
                })
                .collect(),
        })
        .collect()
}

/// (http port, CSRF token) of every live language server, newest first.
fn live_servers() -> Vec<(u16, String)> {
    let Some(daemon) = dirs::home_dir().map(|h| h.join(".gemini/antigravity/daemon")) else {
        return Vec::new();
    };
    let mut files: Vec<_> = std::fs::read_dir(daemon)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.starts_with("hub_") && name.ends_with(".json")
        })
        .map(|e| (e.metadata().and_then(|m| m.modified()).ok(), e.path()))
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));

    let Ok(mut system) = sysinfo::System::new() else {
        return Vec::new();
    };
    system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    files
        .iter()
        .filter_map(|(_, path)| {
            let hub: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
            let process = system.process(sysinfo::Pid::from_u32(hub["pid"].as_u64()? as u32))?;
            // A reused pid must not receive the token.
            if !process
                .name()
                .to_string_lossy()
                .to_lowercase()
                .contains("language_server")
            {
                return None;
            }
            let port = u16::try_from(hub["httpPort"].as_u64()?).ok()?;
            Some((port, hub["csrfToken"].as_str()?.to_string()))
        })
        .collect()
}

async fn call(client: &reqwest::Client, port: u16, csrf: &str, method: &str) -> Option<Value> {
    let response = client
        .post(format!("http://127.0.0.1:{port}/{SERVICE}/{method}"))
        .header("Connect-Protocol-Version", "1")
        .header("x-codeium-csrf-token", csrf)
        .json(&serde_json::json!({}))
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.json().await.ok()
}

fn client(timeout: Duration) -> Option<reqwest::Client> {
    reqwest::Client::builder()
        .no_proxy()
        .timeout(timeout)
        .build()
        .ok()
}

/// Email the running Antigravity app is signed in to; None when it is closed or signed out.
pub async fn signed_in_email() -> Option<String> {
    let client = client(Duration::from_secs(3))?;
    for (port, csrf) in tokio::task::spawn_blocking(live_servers).await.ok()? {
        if let Some(status) = call(&client, port, &csrf, "GetUserStatus").await {
            let email = status["userStatus"]["email"].as_str().unwrap_or_default();
            if !email.is_empty() {
                return Some(email.to_string());
            }
        }
    }
    None
}

async fn fetch(email: &str) -> Option<Vec<QuotaGroup>> {
    let client = client(Duration::from_secs(8))?;
    for (port, csrf) in tokio::task::spawn_blocking(live_servers).await.ok()? {
        let Some(status) = call(&client, port, &csrf, "GetUserStatus").await else {
            continue;
        };
        let signed_in = status["userStatus"]["email"].as_str().unwrap_or_default();
        if !signed_in.eq_ignore_ascii_case(email.trim()) {
            continue;
        }
        if let Some(summary) = call(&client, port, &csrf, "RetrieveUserQuotaSummary").await {
            let now = chrono::Utc::now().timestamp_millis();
            return Some(parse_groups(&summary["response"], now));
        }
    }
    None
}

/// Adds groups that only the local app reported; cloud values always win.
fn add_missing(cloud: Option<Vec<QuotaGroup>>, local: Vec<QuotaGroup>) -> Option<Vec<QuotaGroup>> {
    let mut groups = cloud.unwrap_or_default();
    for group in local {
        if !group.buckets.is_empty()
            && !groups
                .iter()
                .any(|g| g.display_name == group.display_name && !g.buckets.is_empty())
        {
            groups.retain(|g| g.display_name != group.display_name);
            groups.push(group);
        }
    }
    (!groups.is_empty()).then_some(groups)
}

/// Completes a cloud summary without a Gemini group from the local app, when it can.
pub async fn complete(cloud: Option<Vec<QuotaGroup>>, email: &str) -> Option<Vec<QuotaGroup>> {
    let has_gemini = cloud
        .iter()
        .flatten()
        .any(|g| is_gemini(g) && !g.buckets.is_empty());
    if has_gemini {
        return cloud;
    }
    match fetch(email).await {
        Some(local) => add_missing(cloud, local),
        None => cloud,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn groups(value: Value) -> Vec<QuotaGroup> {
        parse_groups(&value, 5)
    }

    /// Manual check against the running app: `LOCAL_QUOTA_EMAIL=... cargo test --ignored`.
    #[tokio::test]
    #[ignore]
    async fn live_app_reports_the_gemini_group() {
        let email = std::env::var("LOCAL_QUOTA_EMAIL").unwrap();
        assert!(signed_in_email().await.as_deref() == Some(email.as_str()));
        let groups = complete(None, &email)
            .await
            .expect("app is open and signed in");
        let gemini = groups.iter().find(|g| is_gemini(g)).unwrap();
        for bucket in &gemini.buckets {
            println!("{} {}", bucket.bucket_id, bucket.remaining_fraction);
        }
        assert!(!gemini.buckets.is_empty());
        assert!(complete(None, "nobody@example.test").await.is_none());
    }

    #[test]
    fn omitted_fraction_of_a_named_bucket_is_zero() {
        let parsed = groups(
            serde_json::json!({"groups": [{"displayName": "Gemini Models", "buckets": [
                {"bucketId": "gemini-5h", "window": "5h", "resetTime": "2026-12-25T11:36:22Z"},
                {"bucketId": "gemini-weekly", "window": "weekly", "remainingFraction": 0.45},
                {"displayName": "no identity"}
            ]}]}),
        );
        let buckets = &parsed[0].buckets;
        assert_eq!(buckets.len(), 2);
        assert_eq!(buckets[0].remaining_fraction, 0.0);
        assert_eq!(buckets[1].remaining_fraction, 0.45);
        assert_eq!(buckets[1].observed_at, Some(5));
        assert!(groups(serde_json::json!({})).is_empty());
    }

    #[test]
    fn local_groups_fill_gaps_but_never_replace_cloud_values() {
        let bucket = |id: &str, value: f64| serde_json::json!({"bucketId": id, "window": "weekly", "remainingFraction": value});
        let local = || {
            groups(serde_json::json!({"groups": [
                {"displayName": "Gemini Models", "buckets": [bucket("gemini-weekly", 0.45)]},
                {"displayName": "Claude and GPT models", "buckets": [bucket("3p-weekly", 1.0)]}
            ]}))
        };
        let cloud = groups(serde_json::json!({"groups": [
            {"displayName": "Claude and GPT models", "buckets": [bucket("3p-weekly", 0.0)]}
        ]}));
        let merged = add_missing(Some(cloud), local()).unwrap();
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].buckets[0].remaining_fraction, 0.0);
        assert_eq!(merged[1].buckets[0].remaining_fraction, 0.45);
        assert_eq!(add_missing(None, local()).unwrap().len(), 2);
        assert!(add_missing(None, Vec::new()).is_none());
    }
}
