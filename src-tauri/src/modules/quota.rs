use crate::models::AccountBanInfo;
use crate::models::QuotaData;
use crate::modules::config;
use rquest;
use serde::{Deserialize, Serialize};
use serde_json::json;

// Quota API endpoints (fallback order: Daily → Sandbox)
//
// [FIX Issue #3525] Daily 优先，与官方 Antigravity language_server 的出站端点一致。
// Daily 为官方主力端点；Sandbox 为快速沙箱备用。
//
// 配额读数必须来自与推理相同的 host（`V1_INTERNAL_BASE_URL_FALLBACKS`）。
// Prod (`cloudcode-pa.googleapis.com`) 已在 6a4806e 从推理端点中移除，但它对同一账号
// 返回的 Gemini 配额与 Daily / Sandbox 不一致（耗尽账号报 100%，可用账号报 0%）。
// `EndpointHealthTracker` 会把 Prod 当作健康主端点排在 Sandbox 之前，
// 所以只要 Daily 失败一次，账号页的额度就会在两套数字之间跳变。
const QUOTA_API_ENDPOINTS: [&str; 2] = [
    "https://daily-cloudcode-pa.googleapis.com/v1internal:fetchAvailableModels",
    "https://daily-cloudcode-pa.sandbox.googleapis.com/v1internal:fetchAvailableModels",
];

// Quota Summary API endpoints (weekly + 5h grouped quota, fallback order: Daily → Sandbox)
const QUOTA_SUMMARY_ENDPOINTS: [&str; 2] = [
    "https://daily-cloudcode-pa.googleapis.com/v1internal:retrieveUserQuotaSummary",
    "https://daily-cloudcode-pa.sandbox.googleapis.com/v1internal:retrieveUserQuotaSummary",
];

/// Critical retry threshold: considered near recovery when quota reaches 95%
const NEAR_READY_THRESHOLD: i32 = 95;
const MAX_RETRIES: u32 = 3;
const RETRY_DELAY_SECS: u64 = 30;

#[derive(Debug, Serialize, Deserialize)]
struct QuotaResponse {
    models: std::collections::HashMap<String, crate::models::OfficialModelInfo>,
    #[serde(rename = "deprecatedModelIds")]
    deprecated_model_ids: Option<std::collections::HashMap<String, DeprecatedModelInfo>>,
    #[serde(rename = "agentModelSorts", default)]
    agent_model_sorts: Vec<AgentModelSort>,
    #[serde(rename = "imageGenerationModelIds", default)]
    image_generation_model_ids: Vec<String>,
    #[serde(rename = "tieredModelIds", default)]
    tiered_model_ids: Option<std::collections::HashMap<String, Vec<String>>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct AgentModelSort {
    #[allow(dead_code)]
    #[serde(rename = "displayName")]
    display_name: Option<String>,
    #[serde(default)]
    groups: Vec<AgentModelSortGroup>,
}

#[derive(Debug, Serialize, Deserialize)]
struct AgentModelSortGroup {
    #[serde(rename = "modelIds", default)]
    model_ids: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct DeprecatedModelInfo {
    #[serde(rename = "newModelId")]
    new_model_id: String,
}

#[derive(Debug, Deserialize)]
struct LoadProjectResponse {
    #[serde(rename = "cloudaicompanionProject")]
    project_id: Option<String>,
    #[serde(rename = "currentTier")]
    current_tier: Option<Tier>,
    #[serde(rename = "paidTier")]
    paid_tier: Option<Tier>,
    #[serde(rename = "allowedTiers")]
    allowed_tiers: Option<Vec<Tier>>,
    #[serde(rename = "ineligibleTiers")]
    ineligible_tiers: Option<Vec<IneligibleTier>>,
}

#[derive(Debug, Deserialize)]
struct IneligibleTier {
    #[allow(dead_code)]
    #[serde(rename = "reasonCode")]
    reason_code: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Tier {
    #[allow(dead_code)]
    is_default: Option<bool>,
    id: Option<String>,
    #[allow(dead_code)]
    #[serde(rename = "quotaTier")]
    quota_tier: Option<String>,
    name: Option<String>,
    #[allow(dead_code)]
    slug: Option<String>,
}

fn is_third_party_model(name: &str) -> bool {
    let name = name.trim().to_ascii_lowercase();
    name.starts_with("claude") || name.starts_with("gpt")
}

/// 3P 模型只有在上游给出 remainingFraction 时才算账号已授权。
/// 无 quotaInfo 的 Gemini/Argon 仍由分组配额补齐；这里仅收紧 Claude/GPT 的假 0% 条目。
fn third_party_model_has_authorized_quota(
    name: &str,
    quota_info: &crate::models::official_model::OfficialQuotaInfo,
) -> bool {
    !is_third_party_model(name) || quota_info.remaining_fraction.is_some()
}

/// Get shared HTTP Client (15s timeout) for pure info fetching (No JA3)
async fn create_standard_client(account_id: Option<&str>) -> rquest::Client {
    if let Some(pool) = crate::proxy::proxy_pool::get_global_proxy_pool() {
        pool.get_effective_standard_client(account_id, 15).await
    } else {
        crate::utils::http::get_standard_client()
    }
}

/// Get shared HTTP Client (60s timeout) for pure info fetching (No JA3)
#[allow(dead_code)] // 预留给预热/后台任务调用
async fn create_long_standard_client(account_id: Option<&str>) -> rquest::Client {
    if let Some(pool) = crate::proxy::proxy_pool::get_global_proxy_pool() {
        pool.get_effective_standard_client(account_id, 60).await
    } else {
        crate::utils::http::get_long_standard_client()
    }
}

const CLOUD_CODE_LOAD_PROJECT_ENDPOINTS: [&str; 3] = [
    "https://daily-cloudcode-pa.googleapis.com/v1internal:loadCodeAssist",
    "https://daily-cloudcode-pa.sandbox.googleapis.com/v1internal:loadCodeAssist",
    "https://cloudcode-pa.googleapis.com/v1internal:loadCodeAssist",
];

/// Fetch project ID and subscription tier
async fn fetch_project_id(
    access_token: &str,
    email: &str,
    account_id: Option<&str>,
) -> (Option<String>, Option<String>) {
    let client = create_standard_client(account_id).await;
    let meta = json!({"metadata": {"ideType": "ANTIGRAVITY"}});

    for (ep_idx, ep_url) in CLOUD_CODE_LOAD_PROJECT_ENDPOINTS.iter().enumerate() {
        let res = client
            .post(*ep_url)
            .header(
                rquest::header::AUTHORIZATION,
                format!("Bearer {}", access_token),
            )
            .header(rquest::header::CONTENT_TYPE, "application/json")
            .header(
                rquest::header::USER_AGENT,
                crate::constants::NATIVE_OAUTH_USER_AGENT.as_str(),
            )
            .json(&meta)
            .send()
            .await;

        match res {
            Ok(res) => {
                if res.status().is_success() {
                    if let Ok(data) = res.json::<LoadProjectResponse>().await {
                        let project_id = data.project_id.clone();

                        // 等级提取优先级：
                        // 1. 优先取 paid_tier：若有付费信息（g1-pro-tier / g1-ultra-tier），直接作为权威付费等级；
                        // 2. 其次取 current_tier：若当前生效档位为 free-tier，则为 FREE；
                        // 3. 再次检查 allowed_tiers：若包含且仅能用 free-tier，则为 FREE；
                        // 4. 若 paid_tier 与 current_tier 均为 null（如地理位置受限、受限账号），则权威判为 FREE，绝不误判为 PRO。
                        let raw_tier = data
                            .paid_tier
                            .as_ref()
                            .and_then(|t| t.id.clone().or_else(|| t.name.clone()))
                            .or_else(|| {
                                data.current_tier
                                    .as_ref()
                                    .and_then(|t| t.id.clone().or_else(|| t.name.clone()))
                            })
                            .or_else(|| {
                                data.allowed_tiers.as_ref().and_then(|allowed| {
                                    allowed
                                        .iter()
                                        .find(|t| {
                                            t.id.as_deref() == Some("free-tier")
                                                || t.is_default == Some(true)
                                        })
                                        .and_then(|t| t.id.clone().or_else(|| t.name.clone()))
                                })
                            })
                            .unwrap_or_else(|| "free-tier".to_string());

                        let subscription_tier = {
                            let normalized =
                                crate::models::quota::normalize_subscription_tier(&raw_tier);
                            if crate::models::quota::is_known_tier(&normalized) {
                                Some(normalized)
                            } else {
                                // standard-tier 或其他未知档位安全归入 FREE
                                Some("FREE".to_string())
                            }
                        };

                        if let Some(ref tier) = subscription_tier {
                            crate::modules::logger::log_info(&format!(
                                "📊 [{}] Subscription identified successfully: {}",
                                email, tier
                            ));
                        }

                        if ep_idx > 0 {
                            crate::modules::logger::log_info(&format!(
                                "loadCodeAssist fallback succeeded at endpoint #{}",
                                ep_idx + 1
                            ));
                        }

                        return (project_id, subscription_tier);
                    }
                } else {
                    crate::modules::logger::log_warn(&format!(
                        "⚠️  [{}] loadCodeAssist failed at {}: Status: {}",
                        email,
                        ep_url,
                        res.status()
                    ));
                    continue;
                }
            }
            Err(e) => {
                crate::modules::logger::log_error(&format!(
                    "❌ [{}] loadCodeAssist network error at {}: {}",
                    email, ep_url, e
                ));
                continue;
            }
        }
    }

    (None, None)
}

/// 解析账号的 project_id（控制面查询，仅用于给数据面封禁探针补齐 project 上下文）。
pub async fn resolve_project_id(
    access_token: &str,
    email: &str,
    account_id: Option<&str>,
) -> Option<String> {
    fetch_project_id(access_token, email, account_id).await.0
}

/// Unified entry point for fetching account quota
pub async fn fetch_quota(
    access_token: &str,
    email: &str,
    account_id: Option<&str>,
) -> crate::error::AppResult<(QuotaData, Option<String>)> {
    fetch_quota_with_cache(access_token, email, None, account_id).await
}

/// Fetch quota with cache support
pub async fn fetch_quota_with_cache(
    access_token: &str,
    email: &str,
    cached_project_id: Option<&str>,
    account_id: Option<&str>,
) -> crate::error::AppResult<(QuotaData, Option<String>)> {
    use crate::error::AppError;

    // `loadCodeAssist` 是订阅等级的唯一权威来源，必须每次都调用。
    //
    // 历史实现为了「省一次 API 调用」，在 project_id 已缓存且账号已有 tier 时直接跳过
    // loadCodeAssist。后果是：一个账号一旦被写入错误的 tier，就再也不可能被纠正
    // —— 这正是「免费账号被标记成 Pro 后永远是 Pro」无法自愈的原因。
    //
    // 而实测三个接口（fetchAvailableModels / retrieveUserQuotaSummary / loadCodeAssist）
    // 都完全忽略 project 字段，缓存 project_id 本身不带来任何收益，
    // 这个「优化」只剩副作用，因此移除。
    //
    // 现在：始终调用；仅在上游返回空值时用缓存/已存值兜底，避免网络抖动把数据抹掉。
    let (fresh_project_id, fresh_tier) = fetch_project_id(access_token, email, account_id).await;

    let project_id = fresh_project_id.or_else(|| cached_project_id.map(|s| s.to_string()));

    let existing_tier = account_id
        .and_then(|id| crate::modules::load_account(id).ok())
        .and_then(|acc| acc.quota.and_then(|q| q.subscription_tier));

    // 上游值优先；上游这次没给（网络失败 / 未识别）才保留旧值。
    let subscription_tier = fresh_tier.or(existing_tier);

    // We keep project_id to store in the DB, but we NO LONGER force inject it into payload if it's absent

    let client = create_standard_client(account_id).await;
    let payload = if let Some(ref pid) = project_id {
        json!({ "project": pid })
    } else {
        json!({}) // Empty payload fallback
    };

    let mut last_non_403_error: Option<AppError> = None;

    for (ep_idx, ep_url) in QUOTA_API_ENDPOINTS.iter().enumerate() {
        let has_next = ep_idx + 1 < QUOTA_API_ENDPOINTS.len();

        match client
            .post(*ep_url)
            .bearer_auth(access_token)
            .header(
                rquest::header::USER_AGENT,
                crate::constants::NATIVE_OAUTH_USER_AGENT.as_str(),
            )
            .json(&payload)
            .send()
            .await
        {
            Ok(response) => {
                // Convert HTTP error status to AppError
                if let Err(_) = response.error_for_status_ref() {
                    let status = response.status();

                    if status == rquest::StatusCode::FORBIDDEN {
                        let text = response.text().await.map_err(AppError::from)?;
                        if crate::models::account::is_non_account_403_error(&text) {
                            last_non_403_error = Some(AppError::Unknown(format!(
                                "Quota endpoint {ep_url} rejected request (HTTP 403)"
                            )));
                            continue;
                        }
                        if has_next {
                            continue;
                        }
                        return quota_after_final_403(last_non_403_error, subscription_tier)
                            .map(|q| (q, project_id));
                    }

                    let text = response.text().await.unwrap_or_default();

                    // 429/5xx: fallback to next endpoint
                    if has_next
                        && (status == rquest::StatusCode::TOO_MANY_REQUESTS
                            || status.is_server_error())
                    {
                        crate::modules::logger::log_warn(&format!(
                            "Quota API {} returned {}, falling back to next endpoint",
                            ep_url, status
                        ));
                        last_non_403_error =
                            Some(AppError::Unknown(format!("HTTP {} - {}", status, text)));
                        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                        continue; // 换下一个 endpoint
                    }

                    return Err(AppError::Unknown(format!(
                        "API Error: {} - {}",
                        status, text
                    )));
                }

                if ep_idx > 0 {
                    crate::modules::logger::log_info(&format!(
                        "Quota API fallback succeeded at endpoint #{}",
                        ep_idx + 1
                    ));
                }

                let quota_response: QuotaResponse =
                    response.json().await.map_err(AppError::from)?;

                let mut quota_data = QuotaData::new();

                // Use debug level for detailed info to avoid console noise
                tracing::debug!("Quota API returned {} models", quota_response.models.len());

                let mut official_supported_ids = std::collections::HashSet::new();
                for sort in &quota_response.agent_model_sorts {
                    for group in &sort.groups {
                        for id in &group.model_ids {
                            official_supported_ids.insert(id.trim().to_lowercase());
                        }
                    }
                }
                for id in &quota_response.image_generation_model_ids {
                    official_supported_ids.insert(id.trim().to_lowercase());
                }
                if let Some(ref tiered_map) = quota_response.tiered_model_ids {
                    for ids in tiered_map.values() {
                        for id in ids {
                            official_supported_ids.insert(id.trim().to_lowercase());
                        }
                    }
                }
                let deprecated_redirects: std::collections::HashMap<String, String> =
                    quota_response
                        .deprecated_model_ids
                        .as_ref()
                        .map(|dep| {
                            dep.iter()
                                .map(|(old_id, info)| (old_id.clone(), info.new_model_id.clone()))
                                .collect()
                        })
                        .unwrap_or_default();
                crate::models::OfficialModelCatalog::sync_live_catalog(
                    Some(email),
                    quota_response.models.clone(),
                    &official_supported_ids,
                    quota_response.tiered_model_ids.as_ref(),
                    (!deprecated_redirects.is_empty()).then_some(&deprecated_redirects),
                );

                for (name, info) in quota_response.models {
                    if let Some(quota_info) = info.quota_info {
                        if !third_party_model_has_authorized_quota(&name, &quota_info) {
                            tracing::debug!(
                                "Skipping unauthorized third-party model quota entry: {}",
                                name
                            );
                            continue;
                        }
                        let percentage = quota_info
                            .remaining_fraction
                            .map(|f| (f * 100.0) as i32)
                            .unwrap_or(0);

                        let reset_time = quota_info.reset_time.clone().unwrap_or_default();

                        // Only keep models we care about (exclude internal chat models)
                        if name.starts_with("gemini")
                            || name.starts_with("claude")
                            || name.starts_with("gpt")
                            || name.starts_with("image")
                            || name.starts_with("imagen")
                        {
                            let model_quota = crate::models::quota::ModelQuota {
                                name,
                                percentage,
                                reset_time,
                                display_name: info.display_name,
                                supports_images: info.supports_images,
                                supports_thinking: info.supports_thinking,
                                thinking_budget: info.thinking_budget.map(|v| v as i32),
                                recommended: info.recommended,
                                max_tokens: info.max_tokens.map(|v| v as i32),
                                max_output_tokens: info.max_output_tokens.map(|v| v as i32),
                                supported_mime_types: info.supported_mime_types,
                            };
                            quota_data.add_model(model_quota);
                        }
                    }
                }

                // Parse deprecated model routing rules
                if let Some(deprecated) = quota_response.deprecated_model_ids {
                    for (old_id, info) in deprecated {
                        // Register forwarding rules (including those mapping to gemini-pro-agent)
                        quota_data
                            .model_forwarding_rules
                            .insert(old_id, info.new_model_id);
                    }
                }

                // 归一化订阅等级。注意：**不再**用模型列表做兜底推断
                // （fetchAvailableModels 对免费号和 Pro 号返回完全相同的全量目录）。
                let final_tier =
                    crate::models::quota::resolve_subscription_tier(subscription_tier.as_deref());
                quota_data.subscription_tier = Some(final_tier);

                // Best-effort: fetch grouped quota summary (weekly + 5h windows).
                // Failure here must not block the primary quota result.
                let quota_groups =
                    fetch_quota_summary(access_token, email, project_id.as_deref(), account_id)
                        .await;
                let mut quota_groups =
                    crate::modules::local_quota::complete(quota_groups, email).await;
                if let Some(groups) = quota_groups.as_mut() {
                    drop_unusable_third_party(groups, &quota_data.models);
                    zero_unusable_remainder(groups);
                }

                // [FIX #3426] Fuse real bucket quotas into models so UI doesn't show fake 100%
                if let Some(ref groups) = quota_groups {
                    for model in quota_data.models.iter_mut() {
                        let name_lower = model.name.to_lowercase();
                        let is_claude_or_gpt =
                            name_lower.starts_with("claude") || name_lower.starts_with("gpt");
                        let is_gemini = name_lower.starts_with("gemini");

                        for group in groups {
                            let gname = group.display_name.to_lowercase();
                            let matches_group = if is_claude_or_gpt {
                                gname.contains("claude")
                                    || gname.contains("gpt")
                                    || gname.contains("3p")
                            } else if is_gemini {
                                gname.contains("gemini")
                                    || (!gname.contains("claude")
                                        && !gname.contains("gpt")
                                        && !gname.contains("3p"))
                            } else {
                                false
                            };

                            if matches_group {
                                // 找到 5h 桶和 weekly 桶，综合计算受限程度最大的实际可用配额
                                let bucket_5h = group.buckets.iter().find(|b| {
                                    let win = b.window.to_lowercase();
                                    let bid = b.bucket_id.to_lowercase();
                                    win.contains("5h")
                                        || bid.contains("5h")
                                        || win.contains("hour")
                                        || bid.contains("hour")
                                });
                                let bucket_weekly = group.buckets.iter().find(|b| {
                                    let win = b.window.to_lowercase();
                                    let bid = b.bucket_id.to_lowercase();
                                    win.contains("week")
                                        || bid.contains("week")
                                        || win.contains("7d")
                                        || bid.contains("7d")
                                });

                                let chosen_bucket = match (bucket_5h, bucket_weekly) {
                                    (Some(h), Some(w)) => {
                                        // 若周配额耗尽 (<= 0.001)，模型直接受限于周配额，重置时间使用周重置
                                        if w.remaining_fraction <= 0.001 {
                                            Some(w)
                                        } else if h.remaining_fraction <= w.remaining_fraction {
                                            Some(h)
                                        } else {
                                            Some(w)
                                        }
                                    }
                                    (Some(h), None) => Some(h),
                                    (None, Some(w)) => Some(w),
                                    _ => group.buckets.first(),
                                };

                                if let Some(b) = chosen_bucket {
                                    model.percentage =
                                        (b.remaining_fraction * 100.0).round() as i32;
                                    if !b.reset_time.is_empty() {
                                        model.reset_time = b.reset_time.clone();
                                    }
                                    break;
                                }
                            }
                        }
                    }
                }

                quota_data.quota_groups = quota_groups;

                return Ok((quota_data, project_id.clone()));
            }
            Err(e) => {
                crate::modules::logger::log_warn(&format!(
                    "Quota API request failed at {}: {}",
                    ep_url, e
                ));
                last_non_403_error = Some(AppError::from(e));
                if has_next {
                    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                }
                continue; // 换下一个 endpoint
            }
        }
    }

    Err(last_non_403_error.unwrap_or_else(|| {
        AppError::Unknown("Quota fetch failed: all endpoints exhausted".to_string())
    }))
}

/// Fetch grouped quota summary (weekly + 5h windows) via retrieveUserQuotaSummary.
///
/// Best-effort: returns `None` on any failure so that the primary 5h quota fetch
/// (fetchAvailableModels) is never blocked by this auxiliary endpoint.
async fn fetch_quota_summary(
    access_token: &str,
    email: &str,
    project_id: Option<&str>,
    account_id: Option<&str>,
) -> Option<Vec<crate::models::quota::QuotaGroup>> {
    let client = create_standard_client(account_id).await;
    let payload = if let Some(pid) = project_id {
        json!({ "project": pid })
    } else {
        json!({})
    };

    for ep_url in QUOTA_SUMMARY_ENDPOINTS.iter() {
        let res = client
            .post(*ep_url)
            .bearer_auth(access_token)
            .header(
                rquest::header::USER_AGENT,
                crate::constants::NATIVE_OAUTH_USER_AGENT.as_str(),
            )
            .json(&payload)
            .send()
            .await;

        match res {
            Ok(response) => {
                let status = response.status();
                if !status.is_success() {
                    crate::modules::logger::log_warn(&format!(
                        "QuotaSummary API {} returned {}, trying next endpoint",
                        ep_url, status
                    ));
                    continue;
                }

                let summary: serde_json::Value = match response.json().await {
                    Ok(s) => s,
                    Err(e) => {
                        crate::modules::logger::log_warn(&format!(
                            "QuotaSummary JSON parse failed for {}: {}",
                            email, e
                        ));
                        return None;
                    }
                };
                if !summary["groups"].is_array() {
                    crate::modules::logger::log_warn(&format!(
                        "QuotaSummary for {} has no groups",
                        email
                    ));
                    return None;
                }
                let groups = crate::modules::local_quota::parse_groups(
                    &summary,
                    chrono::Utc::now().timestamp_millis(),
                );

                tracing::debug!("[{}] QuotaSummary fetched {} groups", email, groups.len());
                return Some(groups);
            }
            Err(e) => {
                crate::modules::logger::log_warn(&format!(
                    "QuotaSummary API request failed at {}: {}",
                    ep_url, e
                ));
                continue;
            }
        }
    }

    None
}

/// Internal fetch quota logic
#[allow(dead_code)]
pub async fn fetch_quota_inner(
    access_token: &str,
    email: &str,
) -> crate::error::AppResult<(QuotaData, Option<String>)> {
    fetch_quota_with_cache(access_token, email, None, None).await
}

/// Batch fetch all account quotas (backup functionality)
#[allow(dead_code)]
pub async fn fetch_all_quotas(
    accounts: Vec<(String, String, String)>,
) -> Vec<(String, crate::error::AppResult<QuotaData>)> {
    let mut results = Vec::new();
    for (id, email, access_token) in accounts {
        let res = fetch_quota(&access_token, &email, Some(&id)).await;
        results.push((email, res.map(|(q, _)| q)));
    }
    results
}

/// Get valid token (auto-refresh if expired)
pub async fn get_valid_token_for_warmup(
    account: &crate::models::account::Account,
) -> Result<(String, String), String> {
    let mut account = account.clone();

    // Check and auto-refresh token
    let new_token =
        crate::modules::oauth::ensure_fresh_token(&account.token, Some(&account.id)).await?;

    // If token changed (meant refreshed), save it
    if new_token.access_token != account.token.access_token {
        account.token = new_token;
        if let Err(e) = crate::modules::account::save_account(&account) {
            crate::modules::logger::log_warn(&format!(
                "[Warmup] Failed to save refreshed token: {}",
                e
            ));
        } else {
            crate::modules::logger::log_info(&format!(
                "[Warmup] Successfully refreshed and saved new token for {}",
                account.email
            ));
        }
    }

    // Fetch project_id
    let (project_id, _) = fetch_project_id(
        &account.token.access_token,
        &account.email,
        Some(&account.id),
    )
    .await;
    let final_pid = project_id.unwrap_or_else(|| "bamboo-precept-lgxtn".to_string());

    Ok((account.token.access_token, final_pid))
}

/// Send warmup request via proxy internal API
pub async fn warmup_model_directly(
    access_token: &str,
    model_name: &str,
    project_id: &str,
    email: &str,
    percentage: i32,
    _account_id: Option<&str>,
) -> bool {
    // Get currently configured proxy port
    let port = config::load_app_config()
        .map(|c| c.proxy.port)
        .unwrap_or(8045);

    let warmup_url = format!("http://127.0.0.1:{}/internal/warmup", port);
    let body = json!({
        "email": email,
        "model": model_name,
        "access_token": access_token,
        "project_id": project_id
    });

    // Use a no-proxy, no-redirect client for the process-local internal capability.
    // A redirect must not replay that credential to another origin.
    let client = match rquest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .no_proxy()
        .redirect(rquest::redirect::Policy::none())
        .build()
    {
        Ok(client) => client,
        Err(_) => {
            crate::modules::logger::log_warn("[Warmup] unable to construct internal client");
            return false;
        }
    };
    let resp = client
        .post(&warmup_url)
        .header("Content-Type", "application/json")
        .header(
            crate::proxy::middleware::internal::INTERNAL_REQUEST_CREDENTIAL_HEADER,
            crate::proxy::middleware::internal::internal_request_credential(),
        )
        .json(&body)
        .send()
        .await;

    match resp {
        Ok(response) => {
            let status = response.status();
            if status.is_success() {
                crate::modules::logger::log_info(&format!(
                    "[Warmup] ✓ Triggered {} for {} (was {}%)",
                    model_name, email, percentage
                ));
                true
            } else {
                let text = response.text().await.unwrap_or_default();
                crate::modules::logger::log_warn(&format!(
                    "[Warmup] ✗ {} for {} (was {}%): HTTP {} - {}",
                    model_name, email, percentage, status, text
                ));
                false
            }
        }
        Err(e) => {
            crate::modules::logger::log_warn(&format!(
                "[Warmup] ✗ {} for {} (was {}%): {}",
                model_name, email, percentage, e
            ));
            false
        }
    }
}

/// Smart warmup for all accounts
pub async fn warm_up_all_accounts() -> Result<String, String> {
    let mut retry_count = 0;

    loop {
        let all_accounts = crate::modules::account::list_accounts().unwrap_or_default();
        // [FIX] 过滤掉禁用反代的账号
        let target_accounts: Vec<_> = all_accounts
            .into_iter()
            .filter(|a| !a.disabled && !a.proxy_disabled)
            .collect();

        if target_accounts.is_empty() {
            return Ok("No accounts available".to_string());
        }

        crate::modules::logger::log_info(&format!(
            "[Warmup] Screening models for {} accounts...",
            target_accounts.len()
        ));

        let mut warmup_items = Vec::new();
        let mut has_near_ready_models = false;

        // Concurrently fetch quotas (batch size 5)
        let batch_size = 5;
        for batch in target_accounts.chunks(batch_size) {
            let mut handles = Vec::new();
            for account in batch {
                let account = account.clone();
                let handle = tokio::spawn(async move {
                    let (token, pid) = match get_valid_token_for_warmup(&account).await {
                        Ok(t) => t,
                        Err(_) => return None,
                    };
                    let quota = fetch_quota_with_cache(
                        &token,
                        &account.email,
                        Some(&pid),
                        Some(&account.id),
                    )
                    .await
                    .ok();
                    Some((account.id.clone(), account.email.clone(), token, pid, quota))
                });
                handles.push(handle);
            }

            for handle in handles {
                if let Ok(Some((id, email, token, pid, Some((fresh_quota, _))))) = handle.await {
                    // [FIX] 预热阶段检测到 403 时，使用统一禁用逻辑，确保账号文件和索引同时更新
                    if fresh_quota.is_forbidden {
                        crate::modules::logger::log_warn(&format!(
                            "[Warmup] Account {} returned 403 Forbidden during quota fetch, marking as forbidden",
                            email
                        ));
                        let _ = crate::modules::account::mark_account_forbidden(
                            &id,
                            "Warmup: 403 Forbidden - quota fetch denied",
                        );
                        continue;
                    }
                    let mut account_warmed_series = std::collections::HashSet::new();
                    for m in fresh_quota.models {
                        if m.percentage >= 100 {
                            let model_to_ping = m.name.clone();

                            // Removed hardcoded whitelist - now warms up any model at 100%
                            if !account_warmed_series.contains(&model_to_ping) {
                                warmup_items.push((
                                    id.clone(),
                                    email.clone(),
                                    model_to_ping.clone(),
                                    token.clone(),
                                    pid.clone(),
                                    m.percentage,
                                ));
                                account_warmed_series.insert(model_to_ping);
                            }
                        } else if m.percentage >= NEAR_READY_THRESHOLD {
                            has_near_ready_models = true;
                        }
                    }
                }
            }
        }

        if !warmup_items.is_empty() {
            let total_before = warmup_items.len();

            // Filter out models warmed up within 4 hours
            warmup_items.retain(|(_, email, model, _, _, _)| {
                let history_key = format!("{}:{}:100", email, model);
                !crate::modules::scheduler::check_cooldown(&history_key, 14400)
            });

            if warmup_items.is_empty() {
                let skipped = total_before;
                crate::modules::logger::log_info(&format!(
                    "[Warmup] Returning to frontend: All models in cooldown, skipped {}",
                    skipped
                ));
                return Ok(format!(
                    "All models are in cooldown, skipped {} items",
                    skipped
                ));
            }

            let total = warmup_items.len();
            let skipped = total_before - total;

            if skipped > 0 {
                crate::modules::logger::log_info(&format!(
                    "[Warmup] Skipped {} models in cooldown, preparing to warmup {}",
                    skipped, total
                ));
            }

            crate::modules::logger::log_info(&format!(
                "[Warmup] 🔥 Starting manual warmup for {} models",
                total
            ));

            tokio::spawn(async move {
                let mut success = 0;
                let batch_size = 3;
                let now_ts = chrono::Utc::now().timestamp();

                for (batch_idx, batch) in warmup_items.chunks(batch_size).enumerate() {
                    let mut handles = Vec::new();

                    for (id, email, model, token, pid, pct) in batch.iter() {
                        let id = id.clone();
                        let email = email.clone();
                        let model = model.clone();
                        let token = token.clone();
                        let pid = pid.clone();
                        let pct = *pct;

                        let handle = tokio::spawn(async move {
                            let result =
                                warmup_model_directly(&token, &model, &pid, &email, pct, Some(&id))
                                    .await;
                            (result, email, model)
                        });
                        handles.push(handle);
                    }

                    for handle in handles {
                        match handle.await {
                            Ok((true, email, model)) => {
                                success += 1;
                                let history_key = format!("{}:{}:100", email, model);
                                crate::modules::scheduler::record_warmup_history(
                                    &history_key,
                                    now_ts,
                                );
                            }
                            _ => {}
                        }
                    }

                    if batch_idx < (warmup_items.len() + batch_size - 1) / batch_size - 1 {
                        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                    }
                }

                crate::modules::logger::log_info(&format!(
                    "[Warmup] Warmup task completed: success {}/{}",
                    success, total
                ));
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                let _ = crate::modules::account::refresh_all_quotas_logic().await;
                crate::modules::log_bridge::emit_accounts_refreshed();
            });
            crate::modules::logger::log_info(&format!(
                "[Warmup] Returning to frontend: Warmup task triggered for {} models",
                total
            ));
            return Ok(format!("Warmup task triggered for {} models", total));
        }

        if has_near_ready_models && retry_count < MAX_RETRIES {
            retry_count += 1;
            crate::modules::logger::log_info(&format!(
                "[Warmup] Critical recovery model detected, waiting {}s to retry ({}/{})",
                RETRY_DELAY_SECS, retry_count, MAX_RETRIES
            ));
            tokio::time::sleep(tokio::time::Duration::from_secs(RETRY_DELAY_SECS)).await;
            continue;
        }

        return Ok("No models need warmup".to_string());
    }
}

/// Warmup for single account
pub async fn warm_up_account(account_id: &str) -> Result<String, String> {
    let accounts = crate::modules::account::list_accounts().unwrap_or_default();
    let account_owned = accounts
        .iter()
        .find(|a| a.id == account_id)
        .cloned()
        .ok_or_else(|| "Account not found".to_string())?;

    if account_owned.disabled || account_owned.proxy_disabled {
        return Err("Account is disabled".to_string());
    }

    let email = account_owned.email.clone();
    let (token, pid) = get_valid_token_for_warmup(&account_owned).await?;
    let (fresh_quota, _) =
        fetch_quota_with_cache(&token, &email, Some(&pid), Some(&account_owned.id))
            .await
            .map_err(|e| format!("Failed to fetch quota: {}", e))?;

    // [FIX] 预热阶段检测到 403 时，使用统一的 mark_account_forbidden 逻辑，
    // 确保账号文件和索引文件同时更新，且前端刷新后能感知到禁用状态
    if fresh_quota.is_forbidden {
        crate::modules::logger::log_warn(&format!(
            "[Warmup] Account {} returned 403 Forbidden during quota fetch, marking as forbidden",
            email
        ));
        let reason = "Warmup: 403 Forbidden - quota fetch denied";
        let _ = crate::modules::account::mark_account_forbidden(account_id, reason);
        return Err("Account is forbidden (403)".to_string());
    }

    let mut models_to_warm = Vec::new();
    let mut warmed_series = std::collections::HashSet::new();

    for m in fresh_quota.models {
        if m.percentage >= 100 {
            let model_name = m.name.clone();

            // Removed hardcoded whitelist - now warms up any model at 100%
            if !warmed_series.contains(&model_name) {
                models_to_warm.push((model_name.clone(), m.percentage));
                warmed_series.insert(model_name);
            }
        }
    }

    if models_to_warm.is_empty() {
        return Ok("No warmup needed".to_string());
    }

    let warmed_count = models_to_warm.len();
    let account_id_clone = account_id.to_string();

    tokio::spawn(async move {
        for (name, pct) in models_to_warm {
            if warmup_model_directly(&token, &name, &pid, &email, pct, Some(&account_id_clone))
                .await
            {
                let history_key = format!("{}:{}:100", email, name);
                let now_ts = chrono::Utc::now().timestamp();
                crate::modules::scheduler::record_warmup_history(&history_key, now_ts);
            }
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }
        let _ = crate::modules::account::refresh_all_quotas_logic().await;
        crate::modules::log_bridge::emit_accounts_refreshed();
    });

    Ok(format!(
        "Successfully triggered warmup for {} model series",
        warmed_count
    ))
}

fn quota_after_final_403(
    last_non_403_error: Option<crate::error::AppError>,
    subscription_tier: Option<String>,
) -> Result<QuotaData, crate::error::AppError> {
    if let Some(error) = last_non_403_error {
        return Err(error);
    }
    crate::modules::logger::log_warn(
        "Account unauthorized (403 Forbidden on every quota endpoint), marking as forbidden",
    );
    let mut quota = QuotaData::new();
    quota.is_forbidden = true;
    quota.subscription_tier = subscription_tier;
    Ok(quota)
}

/// Google answers 429 "Individual quota reached" while its own quota summary still reports about
/// 1.2% of the weekly window, so a weekly remainder that would show as 1% counts as used up.
fn zero_unusable_remainder(groups: &mut [crate::models::quota::QuotaGroup]) {
    for bucket in groups.iter_mut().flat_map(|g| g.buckets.iter_mut()) {
        if bucket.window == "weekly" && bucket.remaining_fraction < 0.015 {
            bucket.remaining_fraction = 0.0;
        }
    }
}

/// The cloud reports a full "Claude and GPT models" group for free accounts too, although they
/// are offered no such model. An empty model list says nothing, so the groups are kept then.
fn drop_unusable_third_party(
    groups: &mut Vec<crate::models::quota::QuotaGroup>,
    models: &[crate::models::quota::ModelQuota],
) {
    let offered = models.iter().any(|m| {
        let name = m.name.to_lowercase();
        name.starts_with("claude") || name.starts_with("gpt")
    });
    if models.is_empty() || offered {
        return;
    }
    groups.retain(|g| {
        let name = g.display_name.to_lowercase();
        !["claude", "gpt", "3p"].iter().any(|key| name.contains(key))
    });
}

#[cfg(test)]
mod endpoint_order_tests {
    use super::*;

    #[test]
    fn third_party_group_needs_an_offered_model() {
        let kept = |models: &[&str]| {
            let mut quota = QuotaData::new();
            for name in models {
                quota.add_model(
                    serde_json::from_value(serde_json::json!(
                        {"name": name, "percentage": 0, "reset_time": ""}
                    ))
                    .unwrap(),
                );
            }
            let mut groups = crate::modules::local_quota::parse_groups(
                &serde_json::json!({"groups": [
                    {"displayName": "Gemini Models", "buckets": []},
                    {"displayName": "Claude and GPT models", "buckets": []}
                ]}),
                0,
            );
            drop_unusable_third_party(&mut groups, &quota.models);
            groups.len()
        };
        assert_eq!(kept(&["gemini-3-flash"]), 1);
        assert_eq!(kept(&["gemini-3-flash", "claude-opus-5-5-medium"]), 2);
        assert_eq!(kept(&[]), 2);
    }

    #[test]
    fn unauthorized_third_party_quota_stays_empty() {
        let unauthorized = crate::models::official_model::OfficialQuotaInfo {
            remaining_fraction: None,
            reset_time: None,
        };
        let authorized = crate::models::official_model::OfficialQuotaInfo {
            remaining_fraction: Some(0.25),
            reset_time: None,
        };
        assert!(!third_party_model_has_authorized_quota(
            "claude-sonnet-4-6",
            &unauthorized
        ));
        assert!(third_party_model_has_authorized_quota(
            "claude-sonnet-4-6",
            &authorized
        ));
        assert!(!third_party_model_has_authorized_quota(
            "gpt-5",
            &unauthorized
        ));
        assert!(third_party_model_has_authorized_quota("gpt-5", &authorized));
        assert!(third_party_model_has_authorized_quota(
            "gemini-3-flash",
            &unauthorized
        ));

        let mut quota = QuotaData::new();
        quota.add_model(
            serde_json::from_value(serde_json::json!({
                "name": "gemini-3-flash",
                "percentage": 50,
                "reset_time": ""
            }))
            .unwrap(),
        );
        let mut groups = crate::modules::local_quota::parse_groups(
            &serde_json::json!({"groups": [
                {"displayName": "Gemini Models", "buckets": []},
                {"displayName": "Claude and GPT models", "buckets": []}
            ]}),
            0,
        );
        drop_unusable_third_party(&mut groups, &quota.models);
        assert_eq!(groups.len(), 1);
    }

    #[test]
    fn weekly_remainder_google_no_longer_serves_counts_as_empty() {
        let mut groups = crate::modules::local_quota::parse_groups(
            &serde_json::json!({"groups": [{"displayName": "Gemini Models", "buckets": [
                {"bucketId": "gemini-weekly", "window": "weekly", "remainingFraction": 0.0116992},
                {"bucketId": "gemini-weekly", "window": "weekly", "remainingFraction": 0.02},
                {"bucketId": "gemini-5h", "window": "5h", "remainingFraction": 0.01}
            ]}]}),
            0,
        );
        zero_unusable_remainder(&mut groups);
        let left: Vec<_> = groups[0]
            .buckets
            .iter()
            .map(|b| b.remaining_fraction)
            .collect();
        assert_eq!(left, [0.0, 0.02, 0.01]);
    }

    #[test]
    fn final_403_only_marks_forbidden_without_other_errors() {
        use crate::error::AppError;
        let previous = AppError::Unknown("HTTP 429".into());
        assert!(matches!(
            quota_after_final_403(Some(previous), None),
            Err(AppError::Unknown(message)) if message == "HTTP 429"
        ));
        let quota = quota_after_final_403(None, Some("PRO".into())).unwrap();
        assert!(quota.is_forbidden);
        assert_eq!(quota.subscription_tier.as_deref(), Some("PRO"));
    }

    // 2026-12-19: Sandbox alone answered 403 for normal accounts; with Sandbox first, every
    // account was marked forbidden. Daily must be tried first, and Sandbox never be the only host.
    #[test]
    fn quota_and_project_lookups_try_daily_before_sandbox() {
        for list in [
            &QUOTA_API_ENDPOINTS[..],
            &QUOTA_SUMMARY_ENDPOINTS[..],
            &CLOUD_CODE_LOAD_PROJECT_ENDPOINTS[..],
        ] {
            assert!(
                list[0].starts_with("https://daily-cloudcode-pa.googleapis.com/"),
                "{}",
                list[0]
            );
            assert!(list.len() > 1 && list.iter().skip(1).any(|u| u.contains("sandbox")));
        }
    }
}

/// 账号状态探测结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BanProbeOutcome {
    /// 数据面推理端点明确返回封禁证据。
    Banned(AccountBanInfo),
    /// 数据面推理端点明确返回账号验证挑战，保留原始响应以提取验证链接。
    ValidationRequired(String),
    /// 数据面推理端点返回 2xx：账号当前可正常推理。
    Healthy,
    /// 网络错误 / 429 / 5xx / 非封禁类 403 等，无法判断（绝不能据此解封）。
    Unknown,
}

const BAN_PROBE_ENDPOINTS: [&str; 2] = [
    "https://daily-cloudcode-pa.googleapis.com/v1internal:generateContent",
    "https://cloudcode-pa.googleapis.com/v1internal:generateContent",
];

async fn create_chrome_client(account_id: Option<&str>) -> rquest::Client {
    if let Some(pool) = crate::proxy::proxy_pool::get_global_proxy_pool() {
        pool.get_effective_client(account_id, 15).await
    } else {
        crate::utils::http::get_client()
    }
}

fn with_consumer_track(request: rquest::RequestBuilder, enabled: bool) -> rquest::RequestBuilder {
    if enabled {
        request.header("X-Aicode-Account-Track", "consumer")
    } else {
        request
    }
}

fn is_validation_challenge_body(body: &str) -> bool {
    let lower = body.to_lowercase();
    lower.contains("validation_required")
        || lower.contains("validation_url")
        || lower.contains("verify your account")
        || lower.contains("further action is required")
}

/// 纯函数：把一次探针响应归类为封禁 / 验证挑战 / 健康 / 未知。
pub(crate) fn classify_ban_probe_response(status: u16, body: &str) -> BanProbeOutcome {
    if crate::models::account::is_html_error_page(body) {
        return BanProbeOutcome::Unknown;
    }

    if (200..300).contains(&status) {
        if body.contains("\"candidates\"") {
            return BanProbeOutcome::Healthy;
        }
        return BanProbeOutcome::Unknown;
    }
    if status != 403 {
        return BanProbeOutcome::Unknown;
    }

    if let Some(info) = AccountBanInfo::classify_upstream(403, body) {
        return BanProbeOutcome::Banned(info);
    }
    if is_validation_challenge_body(body) {
        return BanProbeOutcome::ValidationRequired(body.to_string());
    }
    BanProbeOutcome::Unknown
}

fn format_ban_probe_outcome_label(outcome: &BanProbeOutcome) -> String {
    match outcome {
        BanProbeOutcome::Healthy => "Healthy".to_string(),
        BanProbeOutcome::Banned(info) => format!("Banned({})", info.code),
        BanProbeOutcome::ValidationRequired(_) => "ValidationRequired".to_string(),
        BanProbeOutcome::Unknown => "Unknown".to_string(),
    }
}

// Only log fixed labels. Even short JSON responses can contain credentials.
fn probe_response_detail(body: &str) -> &'static str {
    if body.trim_start().starts_with('<') {
        "HTML"
    } else if body.trim().is_empty() {
        "empty"
    } else if serde_json::from_str::<serde_json::Value>(body).is_ok() {
        "JSON"
    } else {
        "text"
    }
}

fn build_ban_probe_payload(
    project_id: Option<&str>,
    account_id: Option<&str>,
    account_email: Option<&str>,
    session_id: &str,
) -> Option<(String, serde_json::Value)> {
    use crate::models::OfficialModelCatalog;

    let resolved_email = account_email
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            account_id
                .and_then(|id| crate::modules::account::load_account(id).ok())
                .map(|acc| acc.email)
        });

    let probe_model =
        OfficialModelCatalog::select_probe_model_for_account(resolved_email.as_deref())?;
    let base_request = json!({
        "model": &probe_model,
        "contents": [{ "role": "user", "parts": [{ "text": "hi" }] }],
        "systemInstruction": {
            "role": "user",
            "parts": [{ "text": "You are Antigravity, a helpful assistant." }]
        },
        "generationConfig": {
            "maxOutputTokens": 32000,
            "thinkingConfig": {
                "includeThoughts": true,
                "thinkingLevel": "LOW"
            }
        },
        "session_id": session_id
    });

    let payload = crate::proxy::mappers::gemini::wrapper::wrap_request(
        &base_request,
        project_id.unwrap_or(""),
        &probe_model,
        account_id,
        Some(session_id),
        None,
    );
    Some((probe_model, payload))
}

/// 探测账号是否被上游封禁或可恢复。
pub async fn probe_account_ban(
    access_token: &str,
    project_id: Option<&str>,
    account_id: Option<&str>,
    account_email: Option<&str>,
) -> BanProbeOutcome {
    let account_label = account_email
        .filter(|s| !s.trim().is_empty())
        .or(account_id)
        .unwrap_or("<unknown>");

    let session_id = format!(
        "ban_probe_{}_{}",
        chrono::Utc::now().timestamp_millis(),
        &uuid::Uuid::new_v4().to_string()[..8]
    );

    let Some((probe_model, payload)) =
        build_ban_probe_payload(project_id, account_id, account_email, &session_id)
    else {
        tracing::debug!("No active catalog model available for ban probe");
        crate::modules::logger::log_info(&format!(
            "[Probe] account={} model=none endpoint=none status=skipped outcome=Unknown detail=\"no eligible catalog model available for account\"",
            account_label
        ));
        return BanProbeOutcome::Unknown;
    };

    // 对齐常规代理请求的 Chrome TLS/JA3 指纹，降低后台探针与正常流量之间的特征差异（#4201）
    let client = create_chrome_client(account_id).await;
    let mut last_outcome = BanProbeOutcome::Unknown;

    for ep_url in BAN_PROBE_ENDPOINTS {
        let request = client
            .post(ep_url)
            .timeout(std::time::Duration::from_secs(15))
            .bearer_auth(access_token)
            .header(
                rquest::header::USER_AGENT,
                crate::constants::USER_AGENT.as_str(),
            )
            // 显式声明 Connection: close，禁止复用 Google 403 封号后被切断的 TCP 连接
            .header(rquest::header::CONNECTION, "close")
            .json(&payload);
        // [Issue #4357] 消费级账号（aicode-consumers）探针请求携带轨道头
        let response = with_consumer_track(request, project_id == Some("aicode-consumers"))
            .send()
            .await;

        match response {
            Ok(response) => {
                let status = response.status().as_u16();
                let text = response.text().await.unwrap_or_default();
                let outcome = classify_ban_probe_response(status, &text);
                tracing::debug!(
                    account = account_id.unwrap_or("<unknown>"),
                    model = %probe_model,
                    endpoint = ep_url,
                    %status,
                    outcome = %format_ban_probe_outcome_label(&outcome),
                    "Ban probe completed"
                );
                let detail = if matches!(outcome, BanProbeOutcome::Healthy) {
                    "ok (candidates)".to_string()
                } else {
                    probe_response_detail(&text).to_string()
                };
                crate::modules::logger::log_info(&format!(
                    "[Probe] account={} model={} endpoint={} status={} outcome={} detail=\"{}\"",
                    account_label,
                    probe_model,
                    ep_url,
                    status,
                    format_ban_probe_outcome_label(&outcome),
                    detail
                ));
                match outcome {
                    BanProbeOutcome::Banned(_)
                    | BanProbeOutcome::ValidationRequired(_)
                    | BanProbeOutcome::Healthy => return outcome,
                    BanProbeOutcome::Unknown => {
                        last_outcome = outcome;
                        continue;
                    }
                }
            }
            Err(e) => {
                let detail = if e.is_timeout() {
                    "timeout"
                } else {
                    "transport"
                };
                crate::modules::logger::log_info(&format!(
                    "[Probe] account={} model={} endpoint={} status=network_error outcome=Unknown detail=\"{}\"",
                    account_label,
                    probe_model,
                    ep_url,
                    detail
                ));
                continue;
            }
        }
    }

    last_outcome
}

#[cfg(test)]
mod ban_probe_tests {
    use super::*;

    #[test]
    fn test_ban_probe_payload_requires_account_cache() {
        let _guard = crate::modules::account::SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp_dir =
            std::env::temp_dir().join(format!("abv_probe_cold_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let prev_env = std::env::var("ABV_DATA_DIR").ok();
        std::env::set_var("ABV_DATA_DIR", &temp_dir);

        assert!(build_ban_probe_payload(
            Some("fixture-project"),
            Some("fixture-account"),
            None,
            "fixture-session"
        )
        .is_none());
        if let Some(prev) = prev_env {
            std::env::set_var("ABV_DATA_DIR", prev);
        } else {
            std::env::remove_var("ABV_DATA_DIR");
        }
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_ban_probe_payload_filters_by_account_live_cache_models() {
        let _guard = crate::modules::account::SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp_dir =
            std::env::temp_dir().join(format!("abv_probe_acct_filter_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let prev_env = std::env::var("ABV_DATA_DIR").ok();
        std::env::set_var("ABV_DATA_DIR", &temp_dir);

        let free_available = vec![
            "gemini-3.1-flash-image",
            "gemini-3.8-flash-tiered",
            "gemini-4-hydrogen-low",
            "gemini-helium-low",
            "gemini-nano-banana-3",
        ];
        let live_cache_json = serde_json::json!({
            "schemaVersion": 1,
            "updatedAt": 1_760_000_000,
            "accounts": {
                "ultra@example.com": ["gemini-3.5-flash-lite", "gemini-4-neon-high"],
                "free@example.com": free_available
            },
            "models": {},
            "accountTieredModels": {
                "ultra@example.com": {
                    "flashLite": ["gemini-3.5-flash-lite"],
                    "flash": ["gemini-4-neon-high"]
                }
            },
            "resolvedBackgroundModel": "gemini-3.5-flash-lite"
        });
        std::fs::write(
            temp_dir.join(crate::models::official_model::LIVE_CACHE_FILE_NAME),
            serde_json::to_string_pretty(&live_cache_json).unwrap(),
        )
        .unwrap();

        let (selected_model, payload) = build_ban_probe_payload(
            Some("aicode-consumers"),
            Some("free-acc-id"),
            Some("free@example.com"),
            "session-free",
        )
        .expect("free account must pick an available probe model");

        if let Some(prev) = prev_env {
            std::env::set_var("ABV_DATA_DIR", prev);
        } else {
            std::env::remove_var("ABV_DATA_DIR");
        }
        let _ = std::fs::remove_dir_all(&temp_dir);

        assert!(
            free_available.contains(&selected_model.as_str()),
            "selected probe model {selected_model} must be in free account's available list {free_available:?}"
        );
        assert_ne!(selected_model, "gemini-3.8-flash-medium");
        assert_ne!(selected_model, "gemini-3.5-flash-lite");
        assert_eq!(payload["model"], selected_model);
        assert_eq!(payload["request"]["model"], payload["model"]);
        assert_eq!(payload["project"], "aicode-consumers");
        assert!(payload["request"]["systemInstruction"].is_object());
        assert!(payload["request"]["generationConfig"]["thinkingConfig"].is_object());
        assert!(payload["request"]["sessionId"].is_string());
    }

    #[test]
    fn test_ban_probe_classifies_only_high_confidence_tos_403_as_banned() {
        let tos = r#"{"error":{"code":403,"message":"This service has been disabled in this account for violation of Terms of Service. Please submit an appeal to continue using this product.","status":"PERMISSION_DENIED","details":[{"@type":"type.googleapis.com/google.rpc.ErrorInfo","reason":"TOS_VIOLATION","domain":"cloudcode-pa.googleapis.com"}]}}"#;
        match classify_ban_probe_response(403, tos) {
            BanProbeOutcome::Banned(info) => {
                assert_eq!(info.code, "TOS_VIOLATION");
                assert!(info.message.to_lowercase().contains("terms of service"));
            }
            other => panic!("expected Banned, got {:?}", other),
        }

        assert_eq!(
            classify_ban_probe_response(
                200,
                r#"{"candidates":[{"content":{"parts":[{"text":"hi"}]}}]}"#
            ),
            BanProbeOutcome::Healthy
        );
        assert_eq!(
            classify_ban_probe_response(200, "{}"),
            BanProbeOutcome::Unknown
        );
        assert_eq!(
            classify_ban_probe_response(200, "<html>Proxy Error</html>"),
            BanProbeOutcome::Unknown
        );

        let validation = r#"{"error":{"code":403,"message":"validation_required","details":[{"metadata":{"validation_url":"https://accounts.google.com/challenge"}}]}}"#;
        assert_eq!(
            classify_ban_probe_response(403, validation),
            BanProbeOutcome::ValidationRequired(validation.to_string())
        );
        for body in [
            r#"{"error":{"code":403,"message":"User location is not supported for the API use."}}"#,
            r#"{"error":{"code":403,"message":"Model not found or not available for this account"}}"#,
            r#"{"error":{"code":403,"message":"Permission denied for model gemini-3-pro"}}"#,
        ] {
            assert_eq!(
                classify_ban_probe_response(403, body),
                BanProbeOutcome::Unknown,
                "403 without high-confidence TOS evidence must stay Unknown: {body}"
            );
        }
        assert_eq!(
            classify_ban_probe_response(429, "{}"),
            BanProbeOutcome::Unknown
        );
        assert_eq!(
            classify_ban_probe_response(500, "{}"),
            BanProbeOutcome::Unknown
        );
        assert_eq!(
            classify_ban_probe_response(400, "{}"),
            BanProbeOutcome::Unknown
        );
    }

    #[test]
    fn test_ban_probe_ignores_html_responses() {
        for (status, body) in [
            (
                200,
                r#"<!doctype html><html>Unexpected response: "candidates"</html>"#,
            ),
            (403, "<!doctype html><html>Verify your account</html>"),
            (
                403,
                "<!doctype html><html>Account has been suspended</html>",
            ),
        ] {
            assert_eq!(
                classify_ban_probe_response(status, body),
                BanProbeOutcome::Unknown
            );
        }
    }

    #[test]
    fn test_ban_probe_does_not_treat_generic_permission_denied_as_ban() {
        let body = r#"{"error":{"code":403,"message":"The caller does not have permission","status":"PERMISSION_DENIED"}}"#;
        assert_eq!(
            classify_ban_probe_response(403, body),
            BanProbeOutcome::Unknown
        );
    }

    #[test]
    fn test_probe_log_never_includes_response_content() {
        assert_eq!(probe_response_detail("<html>secret</html>"), "HTML");
        assert_eq!(probe_response_detail(r#"{"token":"secret"}"#), "JSON");
        assert_eq!(probe_response_detail("Bearer secret"), "text");
    }
}
