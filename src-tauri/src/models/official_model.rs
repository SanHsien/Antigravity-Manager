use once_cell::sync::Lazy;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// 对应 Google `v1internal:fetchAvailableModels` 接口返回的单个模型权威数据结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialModelInfo {
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub model_provider: Option<String>,
    #[serde(default)]
    pub api_provider: Option<String>,
    #[serde(default)]
    pub max_output_tokens: Option<i64>,
    #[serde(default)]
    pub max_tokens: Option<i64>,
    #[serde(default)]
    pub supports_thinking: Option<bool>,
    #[serde(default)]
    pub thinking_budget: Option<i64>,
    #[serde(default)]
    pub min_thinking_budget: Option<i64>,
    #[serde(default)]
    pub supports_images: Option<bool>,
    #[serde(default)]
    pub supports_video: Option<bool>,
    #[serde(default)]
    pub recommended: Option<bool>,
    #[serde(default)]
    pub is_internal: Option<bool>,
    #[serde(default)]
    pub tag_title: Option<String>,
    #[serde(default)]
    pub tag_description: Option<String>,
    #[serde(default)]
    pub quota_info: Option<OfficialQuotaInfo>,
    #[serde(default)]
    pub supported_mime_types: Option<HashMap<String, bool>>,
    #[serde(default)]
    pub model_experiments: Option<serde_json::Value>,
    #[serde(default)]
    pub vertex_model_id: Option<String>,
    #[serde(default)]
    pub prompt_templater_type: Option<String>,
    #[serde(default)]
    pub tool_formatter_type: Option<String>,
    /// 官方 `fetchAvailableModels` 里该字段有时是字符串（`"HIGH"`），有时是整数档位（如 `3`）。
    #[serde(default, deserialize_with = "de_flexible_string")]
    pub thinking_level: Option<String>,
    #[serde(default)]
    pub requires_lead_in_generation: Option<bool>,
    #[serde(default)]
    pub requires_no_xml_tool_examples: Option<bool>,
    #[serde(default)]
    pub requires_image_output_outside_function_responses: Option<bool>,
    #[serde(default)]
    pub supports_cumulative_context: Option<bool>,
    #[serde(default)]
    pub supports_estimate_token_counter: Option<bool>,
    #[serde(default)]
    pub add_cursor_to_find_replace_target: Option<bool>,
    #[serde(default)]
    pub tab_jump_print_line_range: Option<bool>,
    /// 官方明确下发的禁用标识 (如 disabled: true)
    #[serde(default)]
    pub disabled: Option<bool>,
}

impl OfficialModelInfo {
    /// 判定模型是否被官方明确标记为禁用
    pub fn is_disabled(&self) -> bool {
        self.disabled == Some(true)
    }
}

/// 官方配额信息结构
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialQuotaInfo {
    pub remaining_fraction: Option<f64>,
    pub reset_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfficialModelsFile {
    pub models: HashMap<String, OfficialModelInfo>,
}

pub(crate) const LIVE_CACHE_FILE_NAME: &str = "official_models_live_cache.json";
const LIVE_CACHE_SCHEMA_VERSION: u32 = 1;

/// 官方 `v1internal:fetchAvailableModels` 下发的分层模型配置 (`tieredModelIds`)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TieredModelConfig {
    #[serde(default)]
    pub flash_lite: Vec<String>,
    #[serde(default)]
    pub flash: Vec<String>,
    #[serde(default)]
    pub pro: Vec<String>,
}

impl TieredModelConfig {
    pub fn from_raw_map(raw: &HashMap<String, Vec<String>>) -> Self {
        let collect = |keys: &[&str]| -> Vec<String> {
            let mut out = Vec::new();
            for key in keys {
                if let Some(list) = raw.get(*key) {
                    for item in list {
                        let trimmed = item.trim();
                        if !trimmed.is_empty() && !out.iter().any(|existing| existing == trimmed) {
                            out.push(trimmed.to_string());
                        }
                    }
                }
            }
            out
        };
        Self {
            flash_lite: collect(&["flashLite", "flash_lite"]),
            flash: collect(&["flash"]),
            pro: collect(&["pro"]),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.flash_lite.is_empty() && self.flash.is_empty() && self.pro.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LiveCatalogCacheFile {
    #[serde(default)]
    pub(crate) schema_version: u32,
    #[serde(default)]
    pub(crate) updated_at: i64,
    #[serde(default)]
    pub(crate) accounts: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub(crate) models: HashMap<String, OfficialModelInfo>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub(crate) account_tiered_models: HashMap<String, TieredModelConfig>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub(crate) deprecated_model_ids: HashMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) resolved_background_model: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct LiveCatalogState {
    cache_path: Option<PathBuf>,
    accounts: HashMap<String, HashSet<String>>,
    live_models: HashMap<String, OfficialModelInfo>,
    account_tiered_models: HashMap<String, TieredModelConfig>,
    deprecated_model_ids: HashMap<String, String>,
    resolved_background_model: Option<String>,
}

impl LiveCatalogState {
    fn from_cache_file(cache_path: Option<PathBuf>, cache: &LiveCatalogCacheFile) -> Self {
        let accounts = cache
            .accounts
            .iter()
            .map(|(k, ids)| (k.trim().to_lowercase(), ids.iter().cloned().collect()))
            .collect();
        let account_tiered_models = cache
            .account_tiered_models
            .iter()
            .map(|(k, cfg)| (k.trim().to_lowercase(), cfg.clone()))
            .collect();
        Self {
            cache_path,
            accounts,
            live_models: cache.models.clone(),
            account_tiered_models,
            deprecated_model_ids: cache.deprecated_model_ids.clone(),
            resolved_background_model: cache.resolved_background_model.clone(),
        }
    }
}

static INITIAL_DISK_CACHE: std::sync::OnceLock<Option<(PathBuf, LiveCatalogCacheFile)>> =
    std::sync::OnceLock::new();

fn initial_disk_cache() -> &'static Option<(PathBuf, LiveCatalogCacheFile)> {
    INITIAL_DISK_CACHE.get_or_init(|| {
        OfficialModelCatalog::resolve_live_cache_path().and_then(|path| {
            OfficialModelCatalog::load_live_cache_from_path(&path).map(|cache| (path, cache))
        })
    })
}

static DYNAMIC_CATALOG: Lazy<RwLock<HashMap<String, OfficialModelInfo>>> = Lazy::new(|| {
    let json_str = include_str!("../../resources/official_models.json");
    let mut catalog = match serde_json::from_str::<OfficialModelsFile>(json_str) {
        Ok(file) => file.models,
        Err(err) => {
            tracing::error!("official_models.json 解析失败，回退到默认模型结构: {err}");
            HashMap::new()
        }
    };
    if let Some((_, cache)) = initial_disk_cache() {
        for (id, info) in &cache.models {
            catalog.insert(id.clone(), info.clone());
        }
    }
    RwLock::new(catalog)
});

static RESOLVED_BACKGROUND_MODEL: Lazy<RwLock<Option<String>>> = Lazy::new(|| {
    let from_disk = initial_disk_cache()
        .as_ref()
        .and_then(|(_, c)| c.resolved_background_model.clone())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !crate::proxy::common::model_mapping::is_retired_model_id(s));
    let initial = from_disk.or_else(|| {
        DYNAMIC_CATALOG.read().ok().and_then(|cat| {
            OfficialModelCatalog::derive_background_candidates(
                &HashMap::new(),
                &HashMap::new(),
                &cat,
            )
            .into_iter()
            .next()
        })
    });
    RwLock::new(initial)
});

/// 接受字符串、数字或 null。数字会被保留成十进制文本，避免官方整数档位把整份目录打崩。
fn de_flexible_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    struct Visitor;

    impl<'de> serde::de::Visitor<'de> for Visitor {
        type Value = Option<String>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a string, number, or null")
        }

        fn visit_unit<E>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_none<E>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
            Ok(Some(value.to_string()))
        }

        fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
            Ok(Some(value))
        }

        fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
            Ok(Some(value.to_string()))
        }

        fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E> {
            Ok(Some(value.to_string()))
        }

        fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E> {
            Ok(Some(value.to_string()))
        }

        fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E> {
            Ok(Some(value.to_string()))
        }
    }

    deserializer.deserialize_any(Visitor)
}

/// 官方模型目录管理器（背景探针选模与 `official_models_live_cache.json` 同步的最小集）
pub struct OfficialModelCatalog;

impl OfficialModelCatalog {
    fn live_recommended_store() -> &'static RwLock<Option<LiveCatalogState>> {
        static STORE: Lazy<RwLock<Option<LiveCatalogState>>> = Lazy::new(|| {
            if let Some((path, cache)) = initial_disk_cache() {
                if !cache.accounts.is_empty() {
                    return RwLock::new(Some(LiveCatalogState::from_cache_file(
                        Some(path.clone()),
                        cache,
                    )));
                }
            }
            RwLock::new(None)
        });
        &STORE
    }

    fn resolve_live_cache_path() -> Option<PathBuf> {
        crate::modules::account::get_data_dir()
            .ok()
            .map(|dir| dir.join(LIVE_CACHE_FILE_NAME))
    }

    /// 读取与当前数据目录匹配的在线目录状态。
    fn effective_live_state() -> Option<LiveCatalogState> {
        let current_path = Self::resolve_live_cache_path();
        if let Ok(guard) = Self::live_recommended_store().read() {
            if let Some(state) = guard.as_ref() {
                if current_path.is_none() || state.cache_path == current_path {
                    return Some(state.clone());
                }
            }
        }
        let path = current_path?;
        let cache = Self::load_live_cache_from_path(&path)?;
        if !cache.models.is_empty() {
            Self::update(cache.models.clone());
        }
        Some(LiveCatalogState::from_cache_file(Some(path), &cache))
    }

    fn compact_live_model_info(info: &OfficialModelInfo) -> OfficialModelInfo {
        let mut compacted = info.clone();
        compacted.quota_info = None;
        compacted.model_experiments = None;
        compacted
    }

    pub(crate) fn load_live_cache_from_path(path: &Path) -> Option<LiveCatalogCacheFile> {
        let raw = std::fs::read_to_string(path).ok()?;
        let parsed: LiveCatalogCacheFile = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(err) => {
                tracing::warn!(
                    "[OfficialCatalog] Failed to parse live cache {:?}, ignoring: {}",
                    path,
                    err
                );
                return None;
            }
        };
        if parsed.schema_version != LIVE_CACHE_SCHEMA_VERSION || parsed.accounts.is_empty() {
            return None;
        }
        Some(parsed)
    }

    pub(crate) fn save_live_cache_to_path(path: &Path, cache: Option<&LiveCatalogCacheFile>) {
        let Some(cache) = cache.filter(|c| !c.accounts.is_empty()) else {
            if path.exists() {
                if let Err(err) = std::fs::remove_file(path) {
                    tracing::warn!(
                        "[OfficialCatalog] Failed to remove empty live cache {:?}: {}",
                        path,
                        err
                    );
                }
            }
            return;
        };

        match serde_json::to_string_pretty(cache) {
            Ok(content) => {
                if let Err(err) = crate::utils::fs::write_atomic(path, content.as_bytes()) {
                    tracing::warn!(
                        "[OfficialCatalog] Failed to persist live cache {:?}: {}",
                        path,
                        err
                    );
                }
            }
            Err(err) => {
                tracing::warn!("[OfficialCatalog] Failed to serialize live cache: {}", err);
            }
        }
    }

    fn persist_live_cache(cache: Option<&LiveCatalogCacheFile>) {
        if let Some(path) = Self::resolve_live_cache_path() {
            Self::save_live_cache_to_path(&path, cache);
        }
    }

    fn build_cache_snapshot(state: &LiveCatalogState) -> LiveCatalogCacheFile {
        let accounts = state
            .accounts
            .iter()
            .map(|(k, ids)| {
                let mut sorted: Vec<String> = ids.iter().cloned().collect();
                sorted.sort();
                (k.clone(), sorted)
            })
            .collect();
        LiveCatalogCacheFile {
            schema_version: LIVE_CACHE_SCHEMA_VERSION,
            updated_at: chrono::Utc::now().timestamp(),
            accounts,
            models: state.live_models.clone(),
            account_tiered_models: state.account_tiered_models.clone(),
            deprecated_model_ids: state.deprecated_model_ids.clone(),
            resolved_background_model: Self::resolved_background_model_from_state(state),
        }
    }

    fn lookup_catalog_info<'a>(
        catalog: &'a HashMap<String, OfficialModelInfo>,
        id: &str,
    ) -> Option<&'a OfficialModelInfo> {
        catalog.get(id).or_else(|| {
            catalog
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(id))
                .map(|(_, v)| v)
        })
    }

    fn resolve_deprecated_redirect(
        raw_id: &str,
        deprecated_redirects: &HashMap<String, String>,
    ) -> String {
        let mut current = raw_id.trim().to_string();
        for _ in 0..4 {
            let next = deprecated_redirects
                .get(&current)
                .or_else(|| {
                    deprecated_redirects
                        .iter()
                        .find(|(k, _)| k.eq_ignore_ascii_case(&current))
                        .map(|(_, v)| v)
                })
                .map(|s| s.trim())
                .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case(&current));
            match next {
                Some(target) => current = target.to_string(),
                None => break,
            }
        }
        current
    }

    fn is_valid_background_candidate(
        id: &str,
        catalog: &HashMap<String, OfficialModelInfo>,
    ) -> bool {
        if id.trim().is_empty()
            || Self::is_excluded_internal_model(id)
            || crate::proxy::common::model_mapping::is_retired_model_id(id)
            || !crate::proxy::common::model_mapping::is_model_compliant_with_baseline(id)
        {
            return false;
        }
        if let Some(info) = Self::lookup_catalog_info(catalog, id) {
            if info.is_disabled() || info.is_internal == Some(true) {
                return false;
            }
        }
        true
    }

    fn is_leaving_soon(id: &str, catalog: &HashMap<String, OfficialModelInfo>) -> bool {
        Self::lookup_catalog_info(catalog, id)
            .and_then(|info| info.tag_title.as_deref())
            .is_some_and(|t| t.eq_ignore_ascii_case("Leaving Soon"))
    }

    /// 依据原生 `fetchAvailableModels` 下发的 `tieredModelIds`（`flashLite` -> `flash`）与
    /// `deprecatedModelIds` 确定性推导后台轻量模型候选链。
    pub fn derive_background_candidates(
        account_tiered: &HashMap<String, TieredModelConfig>,
        deprecated_redirects: &HashMap<String, String>,
        catalog: &HashMap<String, OfficialModelInfo>,
    ) -> Vec<String> {
        if !account_tiered.is_empty() {
            let collect_tier = |selector: fn(&TieredModelConfig) -> &[String]| {
                let mut active: HashMap<String, (usize, usize)> = HashMap::new();
                let mut leaving: HashMap<String, (usize, usize)> = HashMap::new();
                for cfg in account_tiered.values() {
                    let mut seen_in_account = HashSet::new();
                    for (rank, raw_id) in selector(cfg).iter().enumerate() {
                        let resolved =
                            Self::resolve_deprecated_redirect(raw_id, deprecated_redirects);
                        if !Self::is_valid_background_candidate(&resolved, catalog) {
                            continue;
                        }
                        let bucket = if Self::is_leaving_soon(&resolved, catalog) {
                            &mut leaving
                        } else {
                            &mut active
                        };
                        let first_for_account = seen_in_account.insert(resolved.clone());
                        let entry = bucket.entry(resolved).or_insert((rank, 0));
                        if rank < entry.0 {
                            entry.0 = rank;
                        }
                        if first_for_account {
                            entry.1 += 1;
                        }
                    }
                }
                let sort_bucket = |map: HashMap<String, (usize, usize)>| -> Vec<String> {
                    let mut items: Vec<(String, usize, usize)> = map
                        .into_iter()
                        .map(|(id, (min_rank, support))| (id, min_rank, support))
                        .collect();
                    items.sort_by(|a, b| {
                        a.1.cmp(&b.1)
                            .then_with(|| b.2.cmp(&a.2))
                            .then_with(|| a.0.cmp(&b.0))
                    });
                    items.into_iter().map(|(id, _, _)| id).collect()
                };
                (sort_bucket(active), sort_bucket(leaving))
            };

            let (flash_lite_active, flash_lite_leaving) = collect_tier(|c| &c.flash_lite);
            let (flash_active, flash_leaving) = collect_tier(|c| &c.flash);

            let mut out = Vec::new();
            let mut seen = HashSet::new();
            for list in [
                flash_lite_active,
                flash_active,
                flash_lite_leaving,
                flash_leaving,
            ] {
                for id in list {
                    if seen.insert(id.clone()) {
                        out.push(id);
                    }
                }
            }
            return out;
        }

        // 冷启动兜底：无实时 tieredModelIds 时，从静态官方目录提取推荐的 -flash-lite -> 轻量 Gemini 执行模型
        let mut flash_lites: Vec<((u32, u32), String)> = Vec::new();
        let mut light_execs: Vec<((u32, u32), u8, String)> = Vec::new();
        for (id, info) in catalog {
            if info.recommended != Some(true)
                || !Self::is_valid_background_candidate(id, catalog)
                || Self::is_leaving_soon(id, catalog)
            {
                continue;
            }
            let lower = id.to_lowercase();
            let Some(rest) = lower.strip_prefix("gemini-") else {
                continue;
            };
            let Some(ver) = crate::proxy::common::model_mapping::parse_version_tuple(rest) else {
                continue;
            };
            if lower.ends_with("-flash-lite") {
                flash_lites.push((ver, id.clone()));
            } else if !lower.contains("orchestrator")
                && !lower.contains("image")
                && !lower.contains("sonar")
                && !lower.contains("-pro")
                && (lower.ends_with("-tiered-high") || lower.ends_with("-low"))
            {
                let prio = if lower.ends_with("-tiered-high") {
                    0
                } else {
                    1
                };
                light_execs.push((ver, prio, id.clone()));
            }
        }
        flash_lites.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        light_execs.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
        });

        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for (_, id) in flash_lites {
            if seen.insert(id.clone()) {
                out.push(id);
            }
        }
        for (_, _, id) in light_execs {
            if seen.insert(id.clone()) {
                out.push(id);
            }
        }
        out
    }

    /// 获取官方分层元数据推导的后台轻量模型有序候选列表（含内存/磁盘 last-known-good 兜底）。
    pub fn background_model_candidates() -> Vec<String> {
        let live_state = Self::effective_live_state();
        let (account_tiered, deprecated, state_lkg, matched_store_path) = match live_state {
            Some(state) => {
                let matches_store = Self::live_recommended_store()
                    .read()
                    .ok()
                    .and_then(|g| g.as_ref().map(|s| s.cache_path == state.cache_path))
                    .unwrap_or(false);
                (
                    state.account_tiered_models,
                    state.deprecated_model_ids,
                    state.resolved_background_model,
                    matches_store,
                )
            }
            None => (HashMap::new(), HashMap::new(), None, false),
        };

        let catalog_guard = DYNAMIC_CATALOG.read().ok();
        if let Some(ref catalog) = catalog_guard {
            if !account_tiered.is_empty() {
                let candidates =
                    Self::derive_background_candidates(&account_tiered, &deprecated, catalog);
                if !candidates.is_empty() {
                    return candidates;
                }
            }
        }

        let mut fallback = Vec::new();
        let lkg_candidate = if matched_store_path {
            RESOLVED_BACKGROUND_MODEL
                .read()
                .ok()
                .and_then(|g| g.clone())
                .or(state_lkg)
        } else {
            state_lkg
        };
        if let Some(lkg) = lkg_candidate {
            if !lkg.trim().is_empty()
                && !crate::proxy::common::model_mapping::is_retired_model_id(&lkg)
            {
                fallback.push(lkg);
            }
        }

        if let Some(ref catalog) = catalog_guard {
            for id in Self::derive_background_candidates(&HashMap::new(), &deprecated, catalog) {
                if !fallback.iter().any(|existing| existing == &id) {
                    fallback.push(id);
                }
            }
        }
        fallback
    }

    /// 获取当前首选的后台轻量模型（含内存/磁盘 last-known-good）。
    #[cfg(test)]
    pub fn resolved_background_model() -> Option<String> {
        Self::background_model_candidates().into_iter().next()
    }

    /// 查询指定账号在 `official_models_live_cache.json` 中记录的可用模型集合。
    fn live_account_models(account_key: &str) -> Option<HashSet<String>> {
        let key = account_key.trim();
        if key.is_empty() {
            return None;
        }
        // A failed cache write must not authorize an in-memory-only model.
        let cache = Self::load_live_cache_from_path(&Self::resolve_live_cache_path()?)?;
        cache
            .accounts
            .into_iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, ids)| ids.into_iter().collect())
    }

    pub fn select_probe_model_for_account(account_key: Option<&str>) -> Option<String> {
        let available = Self::live_account_models(account_key?)?;
        let candidates = Self::background_model_candidates();
        let catalog = DYNAMIC_CATALOG.read().ok()?;
        let eligible = |id: &String| {
            available.contains(id)
                && Self::is_valid_background_candidate(id, &catalog)
                && !Self::is_leaving_soon(id, &catalog)
        };
        candidates.into_iter().find(eligible).or_else(|| {
            // Other accounts' tiers may omit this account's recommended lightweight model.
            Self::derive_background_candidates(&HashMap::new(), &HashMap::new(), &catalog)
                .into_iter()
                .find(eligible)
        })
    }

    fn resolved_background_model_from_state(state: &LiveCatalogState) -> Option<String> {
        let catalog_guard = DYNAMIC_CATALOG.read().ok();
        let catalog_ref = catalog_guard.as_deref().unwrap_or(&state.live_models);
        Self::derive_background_candidates(
            &state.account_tiered_models,
            &state.deprecated_model_ids,
            catalog_ref,
        )
        .into_iter()
        .next()
        .or_else(|| {
            RESOLVED_BACKGROUND_MODEL
                .read()
                .ok()
                .and_then(|lkg| lkg.clone())
                .filter(|id| {
                    !id.trim().is_empty()
                        && !crate::proxy::common::model_mapping::is_retired_model_id(id)
                })
        })
    }

    fn is_excluded_internal_model(id: &str) -> bool {
        id.trim().eq_ignore_ascii_case("gemini-flash-worker-agy")
    }

    pub(crate) fn extract_live_recommended_ids(
        models: &HashMap<String, OfficialModelInfo>,
        official_supported_ids: &HashSet<String>,
    ) -> HashSet<String> {
        let mut recommended = HashSet::new();
        for (id, info) in models {
            if info.is_internal == Some(true)
                || info.is_disabled()
                || Self::is_excluded_internal_model(id)
            {
                continue;
            }
            let lower = id.trim().to_lowercase();
            let is_recommended = if official_supported_ids.is_empty() {
                info.recommended == Some(true) || lower == "gemini-3.1-flash-image"
            } else {
                official_supported_ids.contains(&lower)
            };
            if is_recommended {
                recommended.insert(id.trim().to_string());
            }
        }
        recommended
    }

    pub fn update(models: HashMap<String, OfficialModelInfo>) {
        if let Ok(mut lock) = DYNAMIC_CATALOG.write() {
            for (k, v) in models {
                lock.insert(k, v);
            }
        }
    }

    /// 使用在线 `fetchAvailableModels` 的官方推荐列表与分层元数据同步动态目录并持久化到 `official_models_live_cache.json`
    pub fn sync_live_catalog(
        account_key: Option<&str>,
        models: HashMap<String, OfficialModelInfo>,
        official_supported_ids: &HashSet<String>,
        tiered_models: Option<&HashMap<String, Vec<String>>>,
        deprecated_model_ids: Option<&HashMap<String, String>>,
    ) {
        let recommended = Self::extract_live_recommended_ids(&models, official_supported_ids);
        let compacted_models: Vec<(String, OfficialModelInfo)> = models
            .iter()
            .filter(|(id, info)| {
                info.is_internal != Some(true)
                    && !info.is_disabled()
                    && !Self::is_excluded_internal_model(id)
                    && !id.trim().is_empty()
            })
            .map(|(id, info)| (id.clone(), Self::compact_live_model_info(info)))
            .collect();
        Self::update(models);

        let key = account_key
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "_global".to_string());

        let parsed_tiered = tiered_models.map(TieredModelConfig::from_raw_map);
        let current_path = Self::resolve_live_cache_path();

        let snapshot = if let Ok(mut live_lock) = Self::live_recommended_store().write() {
            if live_lock
                .as_ref()
                .is_some_and(|s| current_path.is_some() && s.cache_path != current_path)
            {
                *live_lock = current_path
                    .as_ref()
                    .and_then(|p| Self::load_live_cache_from_path(p))
                    .map(|c| LiveCatalogState::from_cache_file(current_path.clone(), &c));
            }
            let state = live_lock.get_or_insert_with(|| LiveCatalogState {
                cache_path: current_path.clone(),
                ..Default::default()
            });
            state.cache_path = current_path;
            state.accounts.insert(key.clone(), recommended);
            for (id, info) in compacted_models {
                state.live_models.insert(id, info);
            }
            if let Some(cfg) = parsed_tiered {
                if cfg.is_empty() {
                    state.account_tiered_models.remove(&key);
                } else {
                    state.account_tiered_models.insert(key, cfg);
                }
            }
            if let Some(dep) = deprecated_model_ids {
                for (old_id, new_id) in dep {
                    state
                        .deprecated_model_ids
                        .insert(old_id.clone(), new_id.clone());
                }
            }

            let catalog_guard = DYNAMIC_CATALOG.read().ok();
            let catalog_ref = catalog_guard.as_deref().unwrap_or(&state.live_models);
            let derived = Self::derive_background_candidates(
                &state.account_tiered_models,
                &state.deprecated_model_ids,
                catalog_ref,
            );
            if let Ok(mut bg_lock) = RESOLVED_BACKGROUND_MODEL.write() {
                if let Some(next_bg) = derived.into_iter().next() {
                    *bg_lock = Some(next_bg.clone());
                    state.resolved_background_model = Some(next_bg);
                }
            }
            drop(catalog_guard);
            Some(Self::build_cache_snapshot(state))
        } else {
            None
        };

        if let Some(cache) = snapshot {
            Self::persist_live_cache(Some(&cache));
        }
    }

    #[cfg(test)]
    pub fn has_live_catalog() -> bool {
        Self::effective_live_state()
            .map(|s| !s.accounts.is_empty())
            .unwrap_or(false)
    }

    pub fn remove_live_account(account_key: &str) {
        let key = account_key.trim().to_lowercase();
        if key.is_empty() {
            return;
        }
        let current_path = Self::resolve_live_cache_path();
        let mut updated_snapshot: Option<Option<LiveCatalogCacheFile>> = None;
        if let Ok(mut live_lock) = Self::live_recommended_store().write() {
            if live_lock
                .as_ref()
                .is_some_and(|s| current_path.is_some() && s.cache_path != current_path)
            {
                *live_lock = current_path
                    .as_ref()
                    .and_then(|p| Self::load_live_cache_from_path(p))
                    .map(|c| LiveCatalogState::from_cache_file(current_path.clone(), &c));
            }
            if let Some(state) = live_lock.as_mut() {
                let removed_acc = state.accounts.remove(&key).is_some();
                let removed_tiered = state.account_tiered_models.remove(&key).is_some();
                if removed_acc || removed_tiered {
                    if state.accounts.is_empty() {
                        *live_lock = None;
                        updated_snapshot = Some(None);
                    } else {
                        updated_snapshot = Some(Some(Self::build_cache_snapshot(state)));
                    }
                }
            }
        }
        if let Some(cache_opt) = updated_snapshot {
            Self::persist_live_cache(cache_opt.as_ref());
        }
    }

    #[cfg(test)]
    pub fn try_health_check() -> bool {
        let catalog_ok = DYNAMIC_CATALOG.try_read().is_ok();
        let live_store_ok = Self::live_recommended_store().try_read().is_ok();
        let bg_model_ok = RESOLVED_BACKGROUND_MODEL.try_read().is_ok();
        catalog_ok && live_store_ok && bg_model_ok
    }

    #[cfg(test)]
    pub fn get(model_id: &str) -> Option<OfficialModelInfo> {
        let lock = DYNAMIC_CATALOG.read().ok()?;

        if let Some(info) = lock.get(model_id) {
            return Some(info.clone());
        }

        let aliased = crate::proxy::model_specs::resolve_alias(model_id);
        if let Some(info) = lock.get(&aliased) {
            return Some(info.clone());
        }

        let routed = crate::proxy::common::model_mapping::map_claude_model_to_gemini(model_id);
        if let Some(info) = lock.get(&routed) {
            return Some(info.clone());
        }

        let lower = model_id.to_lowercase();
        for (k, v) in lock.iter() {
            if k.to_lowercase() == lower {
                return Some(v.clone());
            }
        }

        for suffix in ["tiered", "xhigh", "medium", "high", "low", "thinking"] {
            let candidate = format!("{}-{}", lower, suffix);
            if let Some(info) = lock.get(&candidate) {
                return Some(info.clone());
            }
        }

        None
    }

    #[cfg(test)]
    pub fn default_model() -> OfficialModelInfo {
        Self::get("gemini-3.8-flash-high").unwrap_or_else(|| OfficialModelInfo {
            display_name: Some("Gemini 3.8 Flash (High)".to_string()),
            model: "MODEL_PLACEHOLDER_M318".to_string(),
            model_provider: Some("MODEL_PROVIDER_GOOGLE".to_string()),
            api_provider: Some("API_PROVIDER_GOOGLE_GEMINI".to_string()),
            max_output_tokens: Some(65536),
            max_tokens: Some(1048576),
            supports_thinking: Some(true),
            thinking_budget: Some(-1),
            min_thinking_budget: Some(32),
            supports_images: Some(true),
            supports_video: Some(true),
            recommended: Some(true),
            is_internal: None,
            tag_title: Some("Leaving Soon".to_string()),
            tag_description: Some("Default".to_string()),
            quota_info: None,
            supported_mime_types: None,
            model_experiments: None,
            vertex_model_id: None,
            prompt_templater_type: None,
            tool_formatter_type: None,
            thinking_level: None,
            requires_lead_in_generation: None,
            requires_no_xml_tool_examples: None,
            requires_image_output_outside_function_responses: None,
            supports_cumulative_context: None,
            supports_estimate_token_counter: None,
            add_cursor_to_find_replace_target: None,
            tab_jump_print_line_range: None,
            disabled: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_model_info(
        tag_title: Option<&str>,
        recommended: Option<bool>,
        disabled: Option<bool>,
    ) -> OfficialModelInfo {
        let mut info = OfficialModelCatalog::default_model();
        info.tag_title = tag_title.map(str::to_string);
        info.tag_description = None;
        info.recommended = recommended;
        info.is_internal = None;
        info.disabled = disabled;
        info
    }

    fn make_catalog(
        entries: &[(&str, Option<&str>, Option<bool>, Option<bool>)],
    ) -> HashMap<String, OfficialModelInfo> {
        entries
            .iter()
            .map(|(id, title, rec, dis)| ((*id).to_string(), make_model_info(*title, *rec, *dis)))
            .collect()
    }

    #[test]
    fn embedded_catalog_accepts_numeric_thinking_level() {
        let flash = OfficialModelCatalog::get("gemini-2.5-flash")
            .expect("gemini-2.5-flash must load; numeric thinkingLevel used to panic the catalog");
        assert_eq!(flash.thinking_level.as_deref(), Some("1"));

        let high = OfficialModelCatalog::get("gemini-3.8-flash-high")
            .expect("gemini-3.8-flash-high must load from the embedded catalog");
        assert_eq!(high.model, "MODEL_PLACEHOLDER_M318");
        assert_eq!(high.thinking_level.as_deref(), Some("3"));
    }

    #[test]
    fn live_catalog_cache_persists_and_cleans_up_on_disk() {
        let temp_dir =
            std::env::temp_dir().join(format!("abv_live_catalog_cache_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let cache_path = temp_dir.join(LIVE_CACHE_FILE_NAME);

        let mut info = OfficialModelCatalog::default_model();
        info.quota_info = Some(OfficialQuotaInfo {
            remaining_fraction: Some(0.5),
            reset_time: Some("2026-11-14T00:00:00Z".to_string()),
        });
        info.model_experiments = Some(serde_json::json!({"heavy": true}));

        let mut state = LiveCatalogState::default();
        state.accounts.insert(
            "vanskou@outlook.com".to_string(),
            [
                "gemini-4-hydrogen-high".to_string(),
                "gemini-3.5-flash-lite".to_string(),
            ]
            .into_iter()
            .collect(),
        );
        state.live_models.insert(
            "gemini-4-hydrogen-high".to_string(),
            OfficialModelCatalog::compact_live_model_info(&info),
        );
        state.account_tiered_models.insert(
            "vanskou@outlook.com".to_string(),
            TieredModelConfig {
                flash_lite: vec!["gemini-3.5-flash-lite".to_string()],
                flash: vec!["gemini-4-hydrogen-tiered-high".to_string()],
                pro: vec!["gemini-4-hydrogen-tiered-xhigh".to_string()],
            },
        );
        state
            .deprecated_model_ids
            .insert("old-flash".to_string(), "gemini-3.5-flash-lite".to_string());

        let snapshot = OfficialModelCatalog::build_cache_snapshot(&state);
        OfficialModelCatalog::save_live_cache_to_path(&cache_path, Some(&snapshot));
        assert!(cache_path.exists());

        let reloaded = OfficialModelCatalog::load_live_cache_from_path(&cache_path)
            .expect("valid persisted live cache must reload cleanly");
        assert_eq!(
            reloaded
                .accounts
                .get("vanskou@outlook.com")
                .cloned()
                .unwrap(),
            vec![
                "gemini-3.5-flash-lite".to_string(),
                "gemini-4-hydrogen-high".to_string()
            ]
        );
        let reloaded_hy = reloaded.models.get("gemini-4-hydrogen-high").unwrap();
        assert!(reloaded_hy.quota_info.is_none());
        assert!(reloaded_hy.model_experiments.is_none());

        std::fs::write(
            &cache_path,
            r#"{"schemaVersion":999,"accounts":{"a":["b"]}}"#,
        )
        .unwrap();
        assert!(OfficialModelCatalog::load_live_cache_from_path(&cache_path).is_none());

        OfficialModelCatalog::save_live_cache_to_path(&cache_path, None);
        assert!(!cache_path.exists());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn derives_background_candidates_from_tiered_models_and_handles_edge_cases() {
        let _env_guard = crate::modules::account::SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let temp_dir =
            std::env::temp_dir().join(format!("abv_cold_bg_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let prev_env = std::env::var("ABV_DATA_DIR").ok();
        std::env::set_var("ABV_DATA_DIR", &temp_dir);

        assert_eq!(
            OfficialModelCatalog::resolved_background_model().as_deref(),
            Some("gemini-3.5-flash-lite")
        );

        if let Some(prev) = prev_env {
            std::env::set_var("ABV_DATA_DIR", prev);
        } else {
            std::env::remove_var("ABV_DATA_DIR");
        }
        let _ = std::fs::remove_dir_all(&temp_dir);

        let catalog = make_catalog(&[
            ("gemini-3.5-flash-lite", None, Some(true), None),
            ("gemini-4-hydrogen-tiered-high", None, Some(true), None),
            (
                "gemini-3.8-flash-tiered",
                Some("Leaving Soon"),
                Some(true),
                None,
            ),
            ("gemini-4-helium-disabled", None, Some(false), Some(true)),
        ]);
        let deprecated = HashMap::from([(
            "legacy-lite".to_string(),
            "gemini-3.5-flash-lite".to_string(),
        )]);
        let tiered = HashMap::from([
            (
                "free@example.com".to_string(),
                TieredModelConfig {
                    flash_lite: vec![
                        "gemini-4-helium-disabled".to_string(),
                        "legacy-lite".to_string(),
                    ],
                    flash: vec![
                        "gemini-3.8-flash-tiered".to_string(),
                        "gemini-4-hydrogen-tiered-high".to_string(),
                    ],
                    pro: vec![],
                },
            ),
            (
                "ultra@example.com".to_string(),
                TieredModelConfig {
                    flash_lite: vec!["gemini-3.5-flash-lite".to_string()],
                    flash: vec!["gemini-4-hydrogen-tiered-high".to_string()],
                    pro: vec!["gemini-4-hydrogen-tiered-xhigh".to_string()],
                },
            ),
        ]);

        let candidates =
            OfficialModelCatalog::derive_background_candidates(&tiered, &deprecated, &catalog);
        assert_eq!(
            candidates,
            vec![
                "gemini-3.5-flash-lite".to_string(),
                "gemini-4-hydrogen-tiered-high".to_string(),
                "gemini-3.8-flash-tiered".to_string(),
            ]
        );
    }

    #[test]
    fn select_probe_model_for_account_strictly_stays_within_account_live_cache() {
        let _env_guard = crate::modules::account::SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        struct StateRestore {
            prev_env: Option<String>,
            prev_live: Option<LiveCatalogState>,
            prev_bg: Option<String>,
            prev_catalog: HashMap<String, OfficialModelInfo>,
            temp_dir: PathBuf,
        }

        impl Drop for StateRestore {
            fn drop(&mut self) {
                if let Ok(mut live) = OfficialModelCatalog::live_recommended_store().write() {
                    *live = self.prev_live.take();
                }
                if let Ok(mut bg) = RESOLVED_BACKGROUND_MODEL.write() {
                    *bg = self.prev_bg.take();
                }
                if let Ok(mut catalog) = DYNAMIC_CATALOG.write() {
                    *catalog = std::mem::take(&mut self.prev_catalog);
                }
                if let Some(ref prev) = self.prev_env {
                    std::env::set_var("ABV_DATA_DIR", prev);
                } else {
                    std::env::remove_var("ABV_DATA_DIR");
                }
                let _ = std::fs::remove_dir_all(&self.temp_dir);
            }
        }

        let temp_dir = std::env::temp_dir().join(format!(
            "abv_probe_model_filter_test_{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();

        let _restore = StateRestore {
            prev_env: std::env::var("ABV_DATA_DIR").ok(),
            prev_live: OfficialModelCatalog::live_recommended_store()
                .read()
                .unwrap()
                .clone(),
            prev_bg: RESOLVED_BACKGROUND_MODEL.read().unwrap().clone(),
            prev_catalog: DYNAMIC_CATALOG.read().unwrap().clone(),
            temp_dir: temp_dir.clone(),
        };

        std::env::set_var("ABV_DATA_DIR", &temp_dir);
        *OfficialModelCatalog::live_recommended_store()
            .write()
            .unwrap() = None;

        let free1_list = vec![
            "gemini-3.1-flash-image".to_string(),
            "gemini-3.5-flash-lite".to_string(),
            "gemini-3.8-flash-tiered".to_string(),
            "gemini-4-hydrogen-low".to_string(),
            "gemini-helium-low".to_string(),
            "gemini-nano-banana-3".to_string(),
        ];
        let free2_list = vec![
            "gemini-3.1-flash-image".to_string(),
            "gemini-4-hydrogen-low".to_string(),
            "gemini-nano-banana-3".to_string(),
        ];
        let img_only_list = vec![
            "gemini-3.1-flash-image".to_string(),
            "gemini-nano-banana-3".to_string(),
        ];

        let cache = LiveCatalogCacheFile {
            schema_version: LIVE_CACHE_SCHEMA_VERSION,
            updated_at: 1_760_000_000,
            accounts: HashMap::from([
                (
                    "pro@example.com".to_string(),
                    vec![
                        "gemini-4-neon-low".to_string(),
                        "gemini-3.5-flash-lite".to_string(),
                    ],
                ),
                ("free1@example.com".to_string(), free1_list.clone()),
                ("free2@example.com".to_string(), free2_list.clone()),
                ("imgonly@example.com".to_string(), img_only_list),
                (
                    "leaving@example.com".to_string(),
                    vec!["gemini-3.8-flash-tiered".to_string()],
                ),
            ]),
            models: make_catalog(&[
                ("gemini-4-neon-low", None, Some(true), None),
                ("gemini-3.5-flash-lite", None, Some(true), None),
                (
                    "gemini-3.8-flash-tiered",
                    Some("Leaving Soon"),
                    Some(true),
                    None,
                ),
                ("gemini-4-hydrogen-low", None, Some(true), None),
                ("gemini-helium-low", None, Some(true), None),
                ("gemini-3.1-flash-image", None, Some(true), None),
                ("gemini-nano-banana-3", None, Some(true), None),
            ]),
            account_tiered_models: HashMap::from([
                (
                    "pro@example.com".to_string(),
                    TieredModelConfig {
                        flash_lite: vec!["gemini-4-neon-low".to_string()],
                        flash: vec!["gemini-3.5-flash-lite".to_string()],
                        pro: vec![],
                    },
                ),
                (
                    "free1@example.com".to_string(),
                    TieredModelConfig {
                        flash_lite: vec!["gemini-3.5-flash-lite".to_string()],
                        flash: vec!["gemini-3.8-flash-tiered".to_string()],
                        pro: vec![],
                    },
                ),
            ]),
            deprecated_model_ids: HashMap::new(),
            resolved_background_model: Some("gemini-4-neon-low".to_string()),
        };

        let cache_path = temp_dir.join(LIVE_CACHE_FILE_NAME);
        OfficialModelCatalog::save_live_cache_to_path(&cache_path, Some(&cache));

        for key in [
            None,
            Some("missing@example.com"),
            Some("leaving@example.com"),
        ] {
            assert_eq!(
                OfficialModelCatalog::select_probe_model_for_account(key),
                None
            );
        }
        let picked_free1 =
            OfficialModelCatalog::select_probe_model_for_account(Some("FREE1@example.com"))
                .expect("free1 must resolve an eligible probe model");
        assert!(
            free1_list.contains(&picked_free1),
            "picked model {picked_free1} must be in free1's official_models_live_cache list"
        );
        assert_eq!(picked_free1, "gemini-3.5-flash-lite");

        let picked_free2 =
            OfficialModelCatalog::select_probe_model_for_account(Some("free2@example.com"))
                .expect("free2 must resolve an eligible probe model from its own available list");
        assert!(
            free2_list.contains(&picked_free2),
            "picked model {picked_free2} must be in free2's official_models_live_cache list"
        );
        assert_eq!(picked_free2, "gemini-4-hydrogen-low");

        assert_eq!(
            OfficialModelCatalog::select_probe_model_for_account(Some("imgonly@example.com")),
            None
        );
    }

    #[test]
    fn sync_live_catalog_and_remove_live_account_do_not_deadlock_on_rwlock() {
        use std::sync::mpsc;
        use std::time::Duration;

        let _env_guard = crate::modules::account::SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        struct StateRestore {
            prev_env: Option<String>,
            prev_live: Option<LiveCatalogState>,
            prev_bg: Option<String>,
            prev_catalog: HashMap<String, OfficialModelInfo>,
            temp_dir: PathBuf,
        }

        impl Drop for StateRestore {
            fn drop(&mut self) {
                if let Ok(mut live) = OfficialModelCatalog::live_recommended_store().write() {
                    *live = self.prev_live.take();
                }
                if let Ok(mut bg) = RESOLVED_BACKGROUND_MODEL.write() {
                    *bg = self.prev_bg.take();
                }
                if let Ok(mut catalog) = DYNAMIC_CATALOG.write() {
                    *catalog = std::mem::take(&mut self.prev_catalog);
                }
                if let Some(ref prev) = self.prev_env {
                    std::env::set_var("ABV_DATA_DIR", prev);
                } else {
                    std::env::remove_var("ABV_DATA_DIR");
                }
                let _ = std::fs::remove_dir_all(&self.temp_dir);
            }
        }

        let temp_dir = std::env::temp_dir().join(format!(
            "abv_sync_live_catalog_deadlock_test_{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();

        let _restore = StateRestore {
            prev_env: std::env::var("ABV_DATA_DIR").ok(),
            prev_live: OfficialModelCatalog::live_recommended_store()
                .read()
                .unwrap()
                .clone(),
            prev_bg: RESOLVED_BACKGROUND_MODEL.read().unwrap().clone(),
            prev_catalog: DYNAMIC_CATALOG.read().unwrap().clone(),
            temp_dir: temp_dir.clone(),
        };

        std::env::set_var("ABV_DATA_DIR", &temp_dir);
        *OfficialModelCatalog::live_recommended_store()
            .write()
            .unwrap() = None;
        *RESOLVED_BACKGROUND_MODEL.write().unwrap() = None;

        let run_with_timeout = |label: &'static str, f: Box<dyn FnOnce() + Send>| {
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                f();
                let _ = tx.send(());
            });
            rx.recv_timeout(Duration::from_secs(5)).unwrap_or_else(|_| {
                panic!(
                    "{label} timed out after 5s (suspected std::sync::RwLock write-read self-deadlock)"
                )
            });
        };

        run_with_timeout(
            "sync_live_catalog (account 1)",
            Box::new(|| {
                let models = make_catalog(&[
                    ("gemini-3.5-flash-lite", None, Some(true), None),
                    ("gemini-4-hydrogen-high", None, Some(true), None),
                ]);
                let supported: HashSet<String> = [
                    "gemini-3.5-flash-lite".to_string(),
                    "gemini-4-hydrogen-high".to_string(),
                ]
                .into_iter()
                .collect();
                let tiered = HashMap::from([(
                    "flashLite".to_string(),
                    vec!["gemini-3.5-flash-lite".to_string()],
                )]);
                let deprecated = HashMap::from([(
                    "legacy-lite".to_string(),
                    "gemini-3.5-flash-lite".to_string(),
                )]);
                OfficialModelCatalog::sync_live_catalog(
                    Some("acc1@example.com"),
                    models,
                    &supported,
                    Some(&tiered),
                    Some(&deprecated),
                );
            }),
        );

        assert!(OfficialModelCatalog::try_health_check());
        assert!(OfficialModelCatalog::has_live_catalog());
        assert_eq!(
            OfficialModelCatalog::resolved_background_model().as_deref(),
            Some("gemini-3.5-flash-lite")
        );

        let cache_path = temp_dir.join(LIVE_CACHE_FILE_NAME);
        let persisted = OfficialModelCatalog::load_live_cache_from_path(&cache_path)
            .expect("sync_live_catalog must persist live cache snapshot");
        assert_eq!(
            persisted.resolved_background_model.as_deref(),
            Some("gemini-3.5-flash-lite")
        );

        run_with_timeout(
            "sync_live_catalog (account 2)",
            Box::new(|| {
                let models = make_catalog(&[("gemini-3.5-flash-lite", None, Some(true), None)]);
                let supported: HashSet<String> =
                    ["gemini-3.5-flash-lite".to_string()].into_iter().collect();
                let tiered = HashMap::from([(
                    "flashLite".to_string(),
                    vec!["gemini-3.5-flash-lite".to_string()],
                )]);
                OfficialModelCatalog::sync_live_catalog(
                    Some("acc2@example.com"),
                    models,
                    &supported,
                    Some(&tiered),
                    None,
                );
            }),
        );

        run_with_timeout(
            "remove_live_account (account 1, non-empty snapshot path)",
            Box::new(|| {
                OfficialModelCatalog::remove_live_account("acc1@example.com");
            }),
        );
        assert!(OfficialModelCatalog::try_health_check());
        let after_first_remove = OfficialModelCatalog::load_live_cache_from_path(&cache_path)
            .expect("cache must remain present while account 2 still exists");
        assert!(!after_first_remove.accounts.contains_key("acc1@example.com"));
        assert!(after_first_remove.accounts.contains_key("acc2@example.com"));

        run_with_timeout(
            "remove_live_account (account 2, empty cleanup path)",
            Box::new(|| {
                OfficialModelCatalog::remove_live_account("acc2@example.com");
            }),
        );
        assert!(OfficialModelCatalog::try_health_check());
        assert!(!cache_path.exists());
    }
}
