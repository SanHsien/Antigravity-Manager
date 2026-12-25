use super::{quota::QuotaData, token::TokenData};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveLimitStatus {
    pub model: String,
    pub status: u16,
    pub reason: String,
    pub until: i64,
    pub detected_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// 上游封禁证据（如 TOS_VIOLATION）。
///
/// 控制面端点（`loadCodeAssist` / `fetchAvailableModels` /
/// `retrieveUserQuotaSummary` / `countTokens`）对被 TOS 封禁的账号仍会返回 200；
/// 只有数据面推理端点（`v1internal:generateContent` / `streamGenerateContent`）
/// 会在鉴权层返回 403。因此封禁探测必须发送最小推理请求，且配额刷新成功
/// 绝不能作为解封依据；只有数据面探针恢复 2xx 后才可清除封禁。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AccountBanInfo {
    /// 上游 reason code，如 `TOS_VIOLATION`。
    pub code: String,
    /// 上游返回的可读错误消息。
    pub message: String,
    /// 申诉链接（若上游提供）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appeal_url: Option<String>,
}

impl AccountBanInfo {
    /// 判断一次上游响应是否属于账号级封禁。
    ///
    /// 只接受 403；429/5xx/网络错误都属于「状态未知」，绝不能据此封号。
    pub fn classify_upstream(status: u16, body: &str) -> Option<Self> {
        if status != 403 {
            return None;
        }
        Self::classify_text(body)
    }

    /// 从 403 响应体（原始 JSON 或已拼接的日志文本）中识别封禁证据。
    pub fn classify_text(body: &str) -> Option<Self> {
        let lower = body.to_lowercase();

        const BAN_REASON_CODES: [&str; 8] = [
            "tos_violation",
            "terms_of_service_violation",
            "policy_violation",
            "abuse_detected",
            "account_suspended",
            "account_banned",
            "user_disabled",
            "account_disabled",
        ];
        const BAN_PHRASES: [&str; 6] = [
            "violation of terms of service",
            "violation of the terms of service",
            "service has been disabled in this account",
            "account has been suspended",
            "account is suspended",
            "account has been disabled",
        ];

        let reason_code = BAN_REASON_CODES
            .iter()
            .find(|code| lower.contains(*code))
            .map(|code| (*code).to_string());
        let has_phrase = BAN_PHRASES.iter().any(|phrase| lower.contains(*phrase));

        if reason_code.is_none() && !has_phrase {
            return None;
        }

        let mut message: Option<String> = None;
        let mut code = reason_code;
        let mut appeal_url: Option<String> = None;

        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(body) {
            Self::extract_from_json(&parsed, &mut message, &mut code, &mut appeal_url);

            if let Some(inner) = parsed.get("error").and_then(|value| value.as_str()) {
                if let Ok(inner_parsed) = serde_json::from_str::<serde_json::Value>(inner) {
                    Self::extract_from_json(
                        &inner_parsed,
                        &mut message,
                        &mut code,
                        &mut appeal_url,
                    );
                }
            }
        }

        let fallback_message = body
            .trim()
            .strip_prefix("Forbidden (403): ")
            .unwrap_or_else(|| body.trim());
        let message = message
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| {
                if fallback_message.is_empty() {
                    "Upstream account ban detected".to_string()
                } else {
                    fallback_message.chars().take(800).collect()
                }
            });

        if appeal_url.is_none() {
            appeal_url = Self::extract_url_from_text(body);
        }

        Some(Self {
            code: code.unwrap_or_else(|| "BANNED".to_string()),
            message,
            appeal_url: appeal_url.map(|url| {
                url.replace("\\u0026", "&")
                    .trim()
                    .trim_end_matches(|c: char| matches!(c, ',' | '"' | '\\' | '}' | ']'))
                    .to_string()
            }),
        })
    }

    /// 从任意文本中提取完整 URL（支持 JSON 转义的 `https:\/\/...`）。
    pub fn extract_url_from_text(text: &str) -> Option<String> {
        let source = text
            .find("appeal_url")
            .map(|index| &text[index..])
            .or_else(|| text.find("validation_url").map(|index| &text[index..]))
            .unwrap_or(text);

        let regex = regex::Regex::new(r#"https?:\\?/\\?/[^\s"']+"#).ok()?;
        let matched = regex.find(source)?.as_str();
        let decoded = matched
            .replace("\\/", "/")
            .replace("\\u0026", "&")
            .replace("\\u003d", "=")
            .replace("&amp;", "&");
        let trimmed = decoded
            .trim_end_matches(|c: char| matches!(c, ',' | '"' | '\\' | '}' | ']' | ')' | '.'));
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            Some(trimmed.to_string())
        } else {
            None
        }
    }

    fn extract_from_json(
        parsed: &serde_json::Value,
        message: &mut Option<String>,
        code: &mut Option<String>,
        appeal_url: &mut Option<String>,
    ) {
        let error = parsed.get("error").unwrap_or(parsed);

        if message.is_none() {
            if let Some(value) = error.get("message").and_then(|value| value.as_str()) {
                *message = Some(value.to_string());
            }
        }

        if let Some(details) = error.get("details").and_then(|value| value.as_array()) {
            for detail in details {
                if let Some(reason) = detail.get("reason").and_then(|value| value.as_str()) {
                    let lower_reason = reason.to_lowercase();
                    if [
                        "violation",
                        "suspend",
                        "account_disabled",
                        "user_disabled",
                        "ban",
                    ]
                    .iter()
                    .any(|marker| lower_reason.contains(marker))
                    {
                        *code = Some(reason.to_string());
                    }
                }

                if appeal_url.is_none() {
                    if let Some(url) = detail
                        .get("metadata")
                        .and_then(|metadata| metadata.get("appeal_url"))
                        .and_then(|value| value.as_str())
                    {
                        *appeal_url = Some(url.to_string());
                    }
                }

                if appeal_url.is_none() {
                    if let Some(url) = detail
                        .get("links")
                        .and_then(|value| value.as_array())
                        .and_then(|links| {
                            links.iter().find_map(|link| {
                                let description = link
                                    .get("description")
                                    .and_then(|value| value.as_str())
                                    .unwrap_or_default()
                                    .to_lowercase();
                                if description.contains("appeal") {
                                    link.get("url")
                                        .and_then(|value| value.as_str())
                                        .map(|value| value.to_string())
                                } else {
                                    None
                                }
                            })
                        })
                    {
                        *appeal_url = Some(url);
                    }
                }
            }
        }

        if appeal_url.is_none() {
            if let Some(url) = error.get("appeal_url").and_then(|value| value.as_str()) {
                *appeal_url = Some(url.to_string());
            }
        }
    }
}

/// 最近一次数据面推理探针的结论。
///
/// `Unknown` 只表示本次无法判断，绝不等同于健康；账号锁仍由 `banned` /
/// `validation_blocked` / `quota.is_forbidden` 独立表达。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountProbeState {
    Healthy,
    ValidationRequired,
    Banned,
    #[default]
    Unknown,
}

/// 账号数据结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub email: String,
    pub name: Option<String>,
    pub token: TokenData,
    /// 可选的设备指纹，用于切换账号时固定机器信息
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_profile: Option<DeviceProfile>,
    /// 设备指纹历史（生成/采集时记录），不含基线
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub device_history: Vec<DeviceProfileVersion>,
    pub quota: Option<QuotaData>,
    /// Disabled accounts are ignored by the proxy token pool (e.g. revoked refresh_token -> invalid_grant).
    #[serde(default)]
    pub disabled: bool,
    /// Optional human-readable reason for disabling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_reason: Option<String>,
    /// Unix timestamp when the account was disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_at: Option<i64>,
    /// User manually disabled proxy feature (does not affect app usage).
    #[serde(default)]
    pub proxy_disabled: bool,
    #[serde(default)]
    pub manual_proxy_disabled: bool,
    /// Optional human-readable reason for proxy disabling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_disabled_reason: Option<String>,
    /// Unix timestamp when the proxy was disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_disabled_at: Option<i64>,
    /// 受配额保护禁用的模型列表 [NEW #621]
    #[serde(default, skip_serializing_if = "HashSet::is_empty")]
    pub protected_models: HashSet<String>,
    /// Temporary live upstream throttles observed from actual generation requests.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub live_limited_models: HashMap<String, LiveLimitStatus>,
    /// [NEW] 403 验证阻止状态 (VALIDATION_REQUIRED)
    #[serde(default)]
    pub validation_blocked: bool,
    /// [NEW] 验证阻止截止时间戳
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation_blocked_until: Option<i64>,
    /// 最近一次观察到验证挑战的时间，用于诊断展示。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation_blocked_at: Option<i64>,
    /// 账号级验证/封禁锁版本；每次新增或更新系统锁时递增，用于拒绝旧探针解锁并发新增的锁。
    #[serde(default)]
    pub system_lock_revision: u64,
    /// [NEW] 验证阻止原因
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation_blocked_reason: Option<String>,
    /// [NEW] 验证链接 URL (#1522)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation_url: Option<String>,
    /// 上游已确认的账号封禁（如 TOS_VIOLATION）。
    #[serde(default)]
    pub banned: bool,
    /// 封禁原因码（如 `TOS_VIOLATION`）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub banned_code: Option<String>,
    /// 封禁原因（上游可读错误消息）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub banned_reason: Option<String>,
    /// 封禁发现时间戳。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub banned_at: Option<i64>,
    /// 封禁申诉链接（若上游提供）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ban_appeal_url: Option<String>,
    /// 上次获得确定性数据面推理探针结论的时间戳。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_ban_probed_at: Option<i64>,
    /// 最近一次数据面推理探针结论；旧账号缺失时按未知处理。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probe_state: Option<AccountProbeState>,
    pub created_at: i64,
    pub last_used: i64,
    /// 绑定的代理 ID (None = 使用全局代理池)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_id: Option<String>,
    /// 代理绑定时间
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_bound_at: Option<i64>,
    /// 用户自定义标签
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_label: Option<String>,
}

impl Account {
    pub fn new(id: String, email: String, token: TokenData) -> Self {
        let now = chrono::Utc::now().timestamp();
        Self {
            id,
            email,
            name: None,
            token,
            device_profile: None,
            device_history: Vec::new(),
            quota: None,
            disabled: false,
            disabled_reason: None,
            disabled_at: None,
            proxy_disabled: false,
            manual_proxy_disabled: false,
            proxy_disabled_reason: None,
            proxy_disabled_at: None,
            protected_models: HashSet::new(),
            live_limited_models: HashMap::new(),
            validation_blocked: false,
            validation_blocked_until: None,
            validation_blocked_at: None,
            system_lock_revision: 0,
            validation_blocked_reason: None,
            validation_url: None,
            banned: false,
            banned_code: None,
            banned_reason: None,
            banned_at: None,
            ban_appeal_url: None,
            last_ban_probed_at: None,
            probe_state: None,
            created_at: now,
            last_used: now,
            proxy_id: None,
            proxy_bound_at: None,
            custom_label: None,
        }
    }

    pub fn update_last_used(&mut self) {
        self.last_used = chrono::Utc::now().timestamp();
    }

    /// 当前账号是否处于上游确认的封禁状态。
    pub fn is_banned(&self) -> bool {
        self.banned
    }

    /// 将持久化的封禁状态还原为结构化证据。
    pub fn ban_info(&self) -> Option<AccountBanInfo> {
        if !self.banned {
            return None;
        }
        Some(AccountBanInfo {
            code: self
                .banned_code
                .clone()
                .unwrap_or_else(|| "BANNED".to_string()),
            message: self.banned_reason.clone().unwrap_or_default(),
            appeal_url: self.ban_appeal_url.clone(),
        })
    }

    /// 验证锁是否生效。
    pub fn is_validation_block_active(&self, _now: i64) -> bool {
        self.validation_blocked
    }

    /// 验证锁是否已过自动重探冷却期（仍保持阻断，仅允许再次探测）。
    pub fn is_validation_reprobe_due(&self, now: i64) -> bool {
        self.validation_blocked
            && self
                .validation_blocked_until
                .map_or(true, |until| until <= now)
    }

    /// 合并一次探针观测；旧观测不能覆盖并发期间更新的结论。
    pub fn merge_probe_observation(&mut self, observed_at: i64, state: AccountProbeState) {
        if self
            .last_ban_probed_at
            .is_none_or(|previous| observed_at >= previous)
        {
            self.last_ban_probed_at = Some(observed_at);
            self.probe_state = Some(state);
        }
    }

    pub fn update_quota(&mut self, mut quota: QuotaData) {
        // A failed summary keeps the last known buckets. A successful one that omits a bucket is
        // not evidence that an exhausted bucket recovered, but any other old value is just stale:
        // keeping it showed a four-day-old percentage as the current quota.
        let now = chrono::Utc::now().timestamp();
        let has_fresh_groups = quota.quota_groups.as_ref().is_some_and(|g| !g.is_empty());
        if let Some(existing) = &self.quota {
            if let Some(old_groups) = &existing.quota_groups {
                let groups = quota.quota_groups.get_or_insert_with(Vec::new);
                for old_group in old_groups {
                    let index = groups
                        .iter()
                        .position(|g| g.display_name == old_group.display_name)
                        .unwrap_or_else(|| {
                            groups.push(crate::models::quota::QuotaGroup {
                                buckets: Vec::new(),
                                ..old_group.clone()
                            });
                            groups.len() - 1
                        });
                    for old_bucket in &old_group.buckets {
                        let reported = groups[index]
                            .buckets
                            .iter()
                            .any(|b| b.bucket_id == old_bucket.bucket_id);
                        if has_fresh_groups && !reported && !old_bucket.is_exhausted(now) {
                            continue;
                        }
                        let mut previous = old_bucket.clone();
                        let observed_at = *previous
                            .observed_at
                            .get_or_insert(existing.last_updated.saturating_mul(1000));
                        if let Some(current) = groups[index]
                            .buckets
                            .iter_mut()
                            .find(|b| b.bucket_id == previous.bucket_id)
                        {
                            let current_observed_at = current
                                .observed_at
                                .unwrap_or(quota.last_updated.saturating_mul(1000));
                            if current_observed_at <= observed_at {
                                *current = previous;
                            } else {
                                current.retain_cycle_boundary(&previous, current_observed_at);
                            }
                        } else {
                            groups[index].buckets.push(previous);
                        }
                    }
                }
                groups.retain(|g| !g.buckets.is_empty());
            }
        }
        if quota.subscription_tier.is_none() {
            if let Some(ref existing) = self.quota {
                quota.subscription_tier = existing.subscription_tier.clone();
            }
        }
        quota.ensure_subscription_tier();

        // Daily/Sandbox 配额端点对被封禁与 403 账号仍返回 200；一次成功的配额快照
        // 不能抵消数据面推理探针尚未解除的封禁、验证阻断与 403 锁定。
        let had_validation_lock = self.validation_blocked;
        let had_hard_lock = self.banned
            || self.quota.as_ref().is_some_and(|existing| {
                existing.is_forbidden
                    && classify_lock_reason(existing.forbidden_reason.as_deref().unwrap_or(""))
                        != AccountLockKind::Validation
            })
            || (self.proxy_disabled
                && self.proxy_disabled_reason.as_deref().is_some_and(|reason| {
                    matches!(
                        classify_lock_reason(reason),
                        AccountLockKind::HardForbidden | AccountLockKind::Banned
                    )
                }));

        if had_validation_lock && !had_hard_lock {
            quota.is_forbidden = true;
            quota.forbidden_reason = Some(
                self.validation_blocked_reason
                    .clone()
                    .unwrap_or_else(|| "VALIDATION_REQUIRED".to_string()),
            );
        }

        if had_hard_lock {
            quota.is_forbidden = true;
            if quota.forbidden_reason.is_none()
                || quota
                    .forbidden_reason
                    .as_deref()
                    .is_some_and(|r| classify_lock_reason(r) == AccountLockKind::Validation)
            {
                quota.forbidden_reason = self
                    .banned_reason
                    .clone()
                    .or_else(|| {
                        self.quota.as_ref().and_then(|e| {
                            if classify_lock_reason(e.forbidden_reason.as_deref().unwrap_or(""))
                                != AccountLockKind::Validation
                            {
                                e.forbidden_reason.clone()
                            } else {
                                None
                            }
                        })
                    })
                    .or_else(|| {
                        if self.proxy_disabled
                            && matches!(
                                classify_lock_reason(
                                    self.proxy_disabled_reason.as_deref().unwrap_or(""),
                                ),
                                AccountLockKind::HardForbidden | AccountLockKind::Banned
                            )
                        {
                            self.proxy_disabled_reason.clone()
                        } else {
                            None
                        }
                    });
            }
            if self.banned {
                quota.models.clear();
                quota.quota_groups = None;
            }
        }

        self.quota = Some(quota);
    }
}

/// 账号索引数据（accounts.json）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountIndex {
    pub version: String,
    pub accounts: Vec<AccountSummary>,
    pub current_account_id: Option<String>,
    #[serde(default)]
    pub current_target_ide: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_classic_account_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_ide_account_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_agy_account_id: Option<String>,
}

/// 客户端独立当前账号状态（同时指示经典款、Antigravity IDE、Antigravity CLI 三端状态）
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ActiveClientsStatus {
    pub classic_account_id: Option<String>,
    pub classic_email: Option<String>,
    pub ide_account_id: Option<String>,
    pub ide_email: Option<String>,
    pub agy_account_id: Option<String>,
    pub agy_email: Option<String>,
}

/// 账号摘要信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountSummary {
    pub id: String,
    pub email: String,
    pub name: Option<String>,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub proxy_disabled: bool,
    /// 受保护的模型列表 [NEW] 供 UI 显示锁定图标
    #[serde(default, skip_serializing_if = "HashSet::is_empty")]
    pub protected_models: HashSet<String>,
    pub created_at: i64,
    pub last_used: i64,
}

impl AccountIndex {
    pub fn new() -> Self {
        Self {
            version: "2.0".to_string(),
            accounts: Vec::new(),
            current_account_id: None,
            current_target_ide: None,
            current_classic_account_id: None,
            current_ide_account_id: None,
            current_agy_account_id: None,
        }
    }
}

impl Default for AccountIndex {
    fn default() -> Self {
        Self::new()
    }
}

/// 设备指纹（storage.json 中 telemetry 相关字段）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceProfile {
    pub machine_id: String,
    pub mac_machine_id: String,
    pub dev_device_id: String,
    pub sqm_id: String,
}

/// 指纹历史版本
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceProfileVersion {
    pub id: String,
    pub created_at: i64,
    pub label: String,
    pub profile: DeviceProfile,
    #[serde(default)]
    pub is_current: bool,
}

/// 导出账号项（用于备份/迁移）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountExportItem {
    pub email: String,
    pub refresh_token: String,
}

/// 导出账号响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountExportResponse {
    pub accounts: Vec<AccountExportItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AccountLockKind {
    /// 上游确认的账号级封禁（`banned: ...`）。
    Banned,
    /// 明确的账号级 403 锁定。
    HardForbidden,
    /// 人机验证/风控挑战，解除后应允许恢复。
    Validation,
    /// 配额保护，不是 403。
    QuotaProtection,
    /// 用户手动或其他原因。
    Manual,
}

pub(crate) fn classify_lock_reason(reason: &str) -> AccountLockKind {
    let lower = reason.trim().to_ascii_lowercase();
    if lower.starts_with("banned:") {
        return AccountLockKind::Banned;
    }
    if lower.contains("validation_required")
        || lower.contains("verify your account")
        || lower.contains("validation_url")
        || lower.contains("further action is required")
    {
        return AccountLockKind::Validation;
    }
    if lower.starts_with("forbidden (403)") || lower.contains("403 forbidden") {
        return AccountLockKind::HardForbidden;
    }
    if lower == "quota_protection" {
        return AccountLockKind::QuotaProtection;
    }
    AccountLockKind::Manual
}

/// 判定是否属于上游地区不支持（假 403 / 代理出口 IP 地区限制错误）。
/// 该类错误属于网络/代理出口层面的地区问题，不能被定性为账号本身的封禁或模型权限失效。
pub fn is_location_unsupported_error(error_text: &str) -> bool {
    let lower = error_text.to_ascii_lowercase();
    lower.contains("user location is not supported")
        || lower.contains("location not supported")
        || lower.contains("location is not supported")
        || lower.contains("location not allowed")
        || lower.contains("unsupported_location")
}

/// 判定是否属于上游端点级 / 内部网关型 403（如 Google Sandbox 的 ÜberProxy / Sandbox Service Lockdown）。
/// 该类错误由端点访问控制或内部反向代理层触发，与 OAuth 账号本身状态无关，严禁触发账号封禁或模型冻结。
pub fn is_non_account_endpoint_forbidden(error_text: &str) -> bool {
    let trimmed = error_text.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_lowercase();

    if lower.contains("uberproxy")
        || lower.contains("&uuml;berproxy")
        || lower.contains("überproxy")
        || lower.contains("sandbox service lockdown")
        || lower.contains("go/service-lockdown")
        || lower.contains("columbo403.corp.google.com")
        || lower.contains("acl_name=uberproxy")
        || (lower.contains("error code 69") && lower.contains("sandbox"))
    {
        return true;
    }

    // 通用 HTML 网关错误页防线：Google 内部反代/沙箱锁定 HTML 错误页绝不作为 OAuth 账号封禁依据
    let looks_like_html = lower.starts_with("<!doctype html") || lower.starts_with("<html");
    looks_like_html
        && (lower.contains("corp.google.com")
            || lower.contains("google-internal")
            || lower.contains("service-lockdown")
            || (lower.contains("error 403") && lower.contains("google"))
            || (lower.contains("403") && lower.contains("sandbox")))
}

/// 聚合守卫：判定 403 是否属于非账号级错误（出口地区限制 或 端点级/内部网关型 403）。
/// 命中时不得污染账号状态、不得写入 `forbidden_models`、不得禁用账号。
pub fn is_non_account_403_error(error_text: &str) -> bool {
    is_html_error_page(error_text)
        || is_location_unsupported_error(error_text)
        || is_non_account_endpoint_forbidden(error_text)
}

pub const MODEL_FAMILIES: [&str; 7] = ["claude", "gpt", "gemini", "o1", "o3", "o4", "imagen"];

pub(crate) fn is_html_error_page(reason: &str) -> bool {
    let lower = reason.to_lowercase();
    lower.contains("<!doctype html") || lower.contains("<html") || lower.contains("</html>")
}

/// 词边界校验模型 token 是否属于指定模型家族。
///
/// 对短家族名（`o1`/`o3`/`o4`）仅接受 token 开头词边界匹配，避免 `columbo403-link`、`foo4-bar`
/// 或 base64 片段被裸子串误识别为模型 ID。
fn matches_model_family_token(token_lower: &str, family: &str) -> bool {
    if token_lower == family {
        return true;
    }
    let has_delim_prefix = token_lower.starts_with(family)
        && token_lower[family.len()..]
            .chars()
            .next()
            .is_some_and(|c| matches!(c, '-' | '_' | '.' | '@'));
    if has_delim_prefix {
        return true;
    }
    if family.len() <= 2 {
        return false;
    }
    token_lower
        .split(|c: char| matches!(c, '-' | '_' | '.' | '@'))
        .any(|seg| seg == family)
}

/// 从任意文本 token 中清洗并提取有效的模型 ID。
/// 支持处理 Google Vertex / Cloud Code 资源路径（如 `projects/.../models/gemini-3-pro`）。
pub(crate) fn clean_model_token(token: &str) -> Option<String> {
    let token = token.trim_matches(|c: char| {
        matches!(
            c,
            '`' | '\'' | '"' | ':' | '(' | ')' | '[' | ']' | ',' | ';' | '.'
        )
    });
    // 若 token 是资源路径（如 "projects/.../locations/us/publishers/google/models/gemini-3-pro" 或 "s/gemini-3-pro"），取最后一个 `/` 后的片段
    let token = if let Some(slash_idx) = token.rfind('/') {
        &token[slash_idx + 1..]
    } else {
        token
    };
    let token = token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-');
    if token.is_empty() {
        return None;
    }
    // 防误提取：含 `@` 的 token 是邮箱地址（如 gemini-code-assist-user-feedback@google.com），
    // 绝不能当作模型名。
    if token.contains('@') {
        return None;
    }
    // 大小写无关地按词边界/合法前缀校验是否属于已知模型家族
    let token_lower = token.to_lowercase();
    if MODEL_FAMILIES
        .iter()
        .any(|f| matches_model_family_token(&token_lower, f))
    {
        return Some(token.to_string());
    }
    None
}

/// 从 403/禁用原因中提取可冻结的具体模型 scope。
///
/// 只有能明确指向模型家族或模型 token 时才返回 Some；区域/验证/配额项目/端点 HTML 网关错误等
/// 非模型级限制返回 None，避免把整号或端点 403 误记成模型级。
pub(crate) fn forbidden_model_scope(reason: &str) -> Option<String> {
    let trimmed = reason.trim();
    if is_non_account_403_error(trimmed) {
        return None;
    }

    let lower = trimmed.to_lowercase();
    if lower.contains("validation_required")
        || lower.contains("challenge")
        || lower.contains("verify your account")
        || lower.contains("user location")
        || lower.contains("location not supported")
        || lower.contains("location is not supported")
        || lower.contains("location not allowed")
        || lower.contains("quota project")
        // 账号级资格不符（如 "not eligible for Gemini Code Assist"），不是模型级 403。
        // 防止 "please email gemini-code-assist-user-feedback@google.com" 被误提取为模型名。
        || lower.contains("not eligible")
        || lower.contains("code assist")
    {
        return None;
    }

    // 1. 优先提取 "model" 或 "models/" 后的具体模型名或资源路径片段
    if let Some(idx) = lower.find("model") {
        let after_model = &lower[idx + 5..];
        let trimmed = after_model.trim_start_matches(|c: char| {
            c == ' ' || c == '\'' || c == '"' || c == ':' || c == '`' || c == '/'
        });
        let raw_token = trimmed
            .split(|c: char| c == ' ' || c == '\'' || c == '"' || c == '`' || c == ',' || c == ';')
            .next()
            .unwrap_or("");
        if let Some(cleaned) = clean_model_token(raw_token) {
            return Some(cleaned);
        }
    }

    // 2. 扫描带版本号或家族名的合法模型 token
    for raw_token in lower.split(|c: char| {
        c == ' '
            || c == '\''
            || c == '"'
            || c == '`'
            || c == ','
            || c == ';'
            || c == '('
            || c == ')'
            || c == ':'
    }) {
        if let Some(cleaned) = clean_model_token(raw_token) {
            if cleaned.contains('-') {
                return Some(cleaned);
            }
        }
    }

    // 3. Family-only scopes require an explicit denial next to the family name.
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    for family in MODEL_FAMILIES {
        let family_access_denied =
            words.windows(3).any(|window| {
                window[0] == family && window[1] == "access" && window[2] == "denied"
            }) || words.windows(4).any(|window| {
                window[0] == "access"
                    && window[1] == "to"
                    && window[2] == family
                    && window[3] == "denied"
            }) || words
                .windows(5)
                .any(|window| window == ["not", "authorized", "to", "access", family])
                || words
                    .windows(6)
                    .any(|window| window == ["do", "not", "have", "access", "to", family]);
        if family_access_denied {
            return Some(family.to_string());
        }
    }

    None
}

#[cfg(test)]
mod endpoint_tests {
    use super::*;
    #[test]
    fn is_non_account_endpoint_forbidden_detects_uberproxy_and_ignores_real_account_403() {
        let uberproxy_html = r#"<!DOCTYPE html>
<html>
<head><title>&Uuml;berProxy: Error 403</title></head>
<body>
<h1>Error 403 (Forbidden)</h1>
<p>Error Code 69: Access to this sandbox service has been restricted to Google-internal users under Sandbox Service Lockdown. For more information see go/service-lockdown.</p>
<a id="columbo403-link" href="https://columbo403.corp.google.com/up403?acl_name=uberproxy&amp;client=203.0.113.1">Debug</a>
</body>
</html>"#;

        assert!(is_non_account_endpoint_forbidden(uberproxy_html));
        assert!(is_non_account_403_error(uberproxy_html));
        assert!(is_non_account_endpoint_forbidden(
            "ÜberProxy: Error 403 - Sandbox Service Lockdown"
        ));
        assert!(is_non_account_endpoint_forbidden(
            "Error Code 69: restricted sandbox service"
        ));
        assert!(is_non_account_endpoint_forbidden(
            "See go/service-lockdown or https://columbo403.corp.google.com/up403?acl_name=uberproxy"
        ));
        assert!(is_non_account_403_error("User location is not supported"));

        // 绝不误放行真实账号级 / 模型级 403
        assert!(!is_non_account_endpoint_forbidden(
            r#"{"error":{"code":403,"message":"Account suspended due to TOS_VIOLATION","status":"PERMISSION_DENIED"}}"#
        ));
        assert!(!is_non_account_403_error(
            r#"{"error":{"code":403,"message":"The caller does not have permission","status":"PERMISSION_DENIED"}}"#
        ));
        assert!(!is_non_account_endpoint_forbidden(
            r#"{"error":{"code":403,"message":"VALIDATION_REQUIRED: please verify your account"}}"#
        ));
        assert!(!is_non_account_403_error(
            "Forbidden (403): Access denied to models/gemini-3-pro"
        ));
    }

    #[test]
    fn detects_tos_ban_and_extracts_appeal_url() {
        let body = r#"{
            "error": {
                "code": 403,
                "message": "This service has been disabled in this account for violation of Terms of Service. Please submit an appeal to continue using this product.",
                "status": "PERMISSION_DENIED",
                "details": [{
                    "@type": "type.googleapis.com/google.rpc.ErrorInfo",
                    "reason": "TOS_VIOLATION",
                    "domain": "cloudcode-pa.googleapis.com",
                    "metadata": {
                        "uiMessage": "true",
                        "appeal_url": "https://forms.gle/hGzM9MEUv2azZsrb9",
                        "appeal_url_link_text": "Submit Appeal"
                    }
                }]
            }
        }"#;

        let info = AccountBanInfo::classify_upstream(403, body).expect("must detect TOS ban");
        assert_eq!(info.code, "TOS_VIOLATION");
        assert!(info.message.contains("violation of Terms of Service"));
        assert_eq!(
            info.appeal_url.as_deref(),
            Some("https://forms.gle/hGzM9MEUv2azZsrb9")
        );
    }

    #[test]
    fn ignores_non_ban_403_and_non_403_statuses() {
        let validation = r#"{"error":{"code":403,"message":"Validation required","status":"PERMISSION_DENIED","details":[{"reason":"VALIDATION_REQUIRED","metadata":{"validation_url":"https://example.test/verify"}}]}}"#;
        assert!(AccountBanInfo::classify_upstream(403, validation).is_none());

        let ban_body = r#"{"error":{"code":403,"message":"violation of Terms of Service","status":"PERMISSION_DENIED"}}"#;
        assert!(AccountBanInfo::classify_upstream(429, ban_body).is_none());
        assert!(AccountBanInfo::classify_upstream(500, ban_body).is_none());

        let model_suspension = r#"{"error":{"code":403,"message":"This model is temporarily suspended for this account"}}"#;
        assert!(
            AccountBanInfo::classify_upstream(403, model_suspension).is_none(),
            "model-level suspension must not ban the whole account"
        );
    }

    #[test]
    fn extracts_full_escaped_appeal_url_without_truncation() {
        let raw = r#"Forbidden (403): {"error":{"message":"violation of Terms of Service","details":[{"metadata":{"appeal_url":"https:\/\/example.com\/appeal?token=abc\u0026next=https%3A%2F%2Fx.test%2Fa"}}]}}"#;
        let url = AccountBanInfo::extract_url_from_text(raw).expect("must extract URL");
        assert_eq!(
            url,
            "https://example.com/appeal?token=abc&next=https%3A%2F%2Fx.test%2Fa"
        );

        let info = AccountBanInfo::classify_text(raw).expect("must classify ban");
        assert_eq!(
            info.appeal_url.as_deref(),
            Some("https://example.com/appeal?token=abc&next=https%3A%2F%2Fx.test%2Fa")
        );
    }

    #[test]
    fn banned_account_keeps_quota_forbidden_after_successful_refresh() {
        let token = TokenData::new(
            "test".into(),
            "test".into(),
            3600,
            None,
            None,
            None,
            false,
            None,
        );
        let mut account = Account::new("test".into(), "test@test.invalid".into(), token);
        account.banned = true;
        account.banned_code = Some("TOS_VIOLATION".into());
        account.banned_reason = Some("violation of Terms of Service".into());

        let mut fresh_quota = QuotaData::new();
        fresh_quota.is_forbidden = false;
        account.update_quota(fresh_quota);

        let quota = account.quota.as_ref().unwrap();
        assert!(
            quota.is_forbidden,
            "daily quota success must not lift a ban"
        );
        assert_eq!(
            quota.forbidden_reason.as_deref(),
            Some("violation of Terms of Service")
        );
    }

    #[test]
    fn forbidden_account_keeps_quota_forbidden_after_successful_daily_refresh() {
        let token = TokenData::new(
            "test".into(),
            "test".into(),
            3600,
            None,
            None,
            None,
            false,
            None,
        );
        let mut account = Account::new("test".into(), "test@test.invalid".into(), token);
        account.banned = false;
        account.proxy_disabled = true;
        account.proxy_disabled_reason = Some("Forbidden (403): Location not supported".into());
        let mut q = QuotaData::new();
        q.is_forbidden = true;
        q.forbidden_reason = Some("Forbidden (403): Location not supported".into());
        account.quota = Some(q);

        let mut fresh_quota = QuotaData::new();
        fresh_quota.is_forbidden = false;
        account.update_quota(fresh_quota);

        let quota = account.quota.as_ref().unwrap();
        assert!(
            quota.is_forbidden,
            "403 锁定账号接收日配额快照时不得丢失 is_forbidden 状态"
        );
        assert_eq!(
            quota.forbidden_reason.as_deref(),
            Some("Forbidden (403): Location not supported")
        );
    }

    #[test]
    fn does_not_classify_generic_third_party_or_appeal_only_response() {
        let body = r#"{
            "error": {
                "code": 403,
                "message": "Account blocked due to detection of unauthorized third-party software. Appeal here: https://docs.google.com/forms/d/e/1FAIpQLScOJWibQ_-hYuVv63kJTgEqlgAaOwRLGFTbXm-QY1gz8U0CGA/viewform",
                "status": "PERMISSION_DENIED"
            }
        }"#;

        assert!(AccountBanInfo::classify_upstream(403, body).is_none());
    }

    #[test]
    fn ignores_risk_control_and_temporary_lock_responses() {
        let suspicious = r#"{"error":{"code":403,"message":"We detected unusual activity. Verify your account.","details":[{"reason":"SUSPICIOUS_ACTIVITY","metadata":{"validation_url":"https://example.test/verify"}}]}}"#;
        assert!(AccountBanInfo::classify_upstream(403, suspicious).is_none());

        let null_appeal = r#"{"error":{"code":403,"message":"User not authorized to access model claude-3-5-sonnet","details":[{"reason":"MODEL_ACCESS_DENIED","metadata":{"appeal_url":null}}]}}"#;
        assert!(AccountBanInfo::classify_upstream(403, null_appeal).is_none());

        let temporary_lock = r#"{"error":{"code":403,"message":"This account is locked for 60 minutes due to repeated requests."}}"#;
        assert!(AccountBanInfo::classify_upstream(403, temporary_lock).is_none());
    }
}
