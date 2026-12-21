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
    /// [NEW] 验证阻止原因
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation_blocked_reason: Option<String>,
    /// [NEW] 验证链接 URL (#1522)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation_url: Option<String>,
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
            validation_blocked_reason: None,
            validation_url: None,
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

    pub fn update_quota(&mut self, mut quota: QuotaData) {
        // A failed/partial summary is not evidence that a previously observed bucket recovered.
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
            }
        }
        if quota.subscription_tier.is_none() {
            if let Some(ref existing) = self.quota {
                quota.subscription_tier = existing.subscription_tier.clone();
            }
        }
        quota.ensure_subscription_tier();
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
}
