use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub const BASE_URL: &str = "";

// 使用新的错误类型
use crate::api::error::{ApiError, ApiResult};
use crate::api::storage as storage_api;

/// 向后兼容：将 ApiResult<T> 转换为 Result<T, String> 以兼容旧代码
/// 这一步可选：随着时间推移可逐步迁移调用方使用 ApiError
/// 为简化迁移，暂时保留 Result<T, String> 签名，内部错误自动转回 String
fn legacy_error(e: ApiError) -> String {
    e.to_string()
}

pub async fn post<T, R>(url: &str, body: &T) -> Result<R, String>
where
    T: Serialize,
    R: for<'de> Deserialize<'de>,
{
    post_internal::<T, R>(url, body).await.map_err(legacy_error)
}

pub async fn get<R>(url: &str) -> Result<R, String>
where
    R: for<'de> Deserialize<'de>,
{
    get_internal::<R>(url).await.map_err(legacy_error)
}

pub async fn post_chat(message: &str) -> Result<String, String> {
    post_chat_internal(message).await.map_err(legacy_error)
}

pub async fn get_history() -> Result<Vec<ChatMessage>, String> {
    get_history_internal().await.map_err(legacy_error)
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

pub fn get_or_create_session_id() -> String {
    storage_api::get_or_create_session_id()
}

/// [NEW] 强制重置会话 ID，实现"新对话"功能
pub fn reset_session_id() -> String {
    storage_api::reset_session_id()
}

/// 显式切换当前活跃 session ID（用于从历史列表切换会话）
pub fn set_session_id(id: &str) {
    storage_api::set_session_id(id);
}

pub fn get_current_tenant_id() -> String {
    storage_api::get_tenant_id()
}

// ==================== 内部实现（返回 ApiResult） ====================
// 这些函数使用新的 ApiError 类型，提供更精细的错误分类
// 通过上面的公开 API（返回 Result<_, String>）向后兼容

async fn post_internal<T, R>(url: &str, body: &T) -> ApiResult<R>
where
    T: Serialize,
    R: for<'de> Deserialize<'de>,
{
    let full_url = format!("{}{}", BASE_URL, url);
    let tenant_id = storage_api::get_tenant_id();

    let response = Request::post(&full_url)
        .header("X-Tenant-Id", &tenant_id)
        .json(body)
        .map_err(ApiError::from)?
        .send()
        .await
        .map_err(ApiError::from)?;

    if !response.ok() {
        return Err(ApiError::Http(
            response.status(),
            format!("POST {} 失败", url),
        ));
    }

    response.json::<R>().await.map_err(ApiError::from)
}

async fn get_internal<R>(url: &str) -> ApiResult<R>
where
    R: for<'de> Deserialize<'de>,
{
    let full_url = format!("{}{}", BASE_URL, url);
    let tenant_id = storage_api::get_tenant_id();

    let response = Request::get(&full_url)
        .header("X-Tenant-Id", &tenant_id)
        .send()
        .await
        .map_err(ApiError::from)?;

    if !response.ok() {
        return Err(ApiError::Http(
            response.status(),
            format!("GET {} 失败", url),
        ));
    }

    response.json::<R>().await.map_err(ApiError::from)
}

async fn post_chat_internal(message: &str) -> ApiResult<String> {
    let full_url = format!("{}/agent/chat", BASE_URL);
    let tenant_id = storage_api::get_tenant_id();

    let response = Request::post(&full_url)
        .header("Content-Type", "text/plain")
        .header("X-Tenant-Id", &tenant_id)
        .body(message)
        .map_err(ApiError::from)?
        .send()
        .await
        .map_err(ApiError::from)?;

    if !response.ok() {
        return Err(ApiError::Http(response.status(), "Chat 请求失败".into()));
    }

    response.text().await.map_err(ApiError::from)
}

async fn get_history_internal() -> ApiResult<Vec<ChatMessage>> {
    let session_id = storage_api::get_or_create_session_id();
    let tenant_id = storage_api::get_tenant_id();
    let full_url = format!("{}/agent/history", BASE_URL);

    let response = Request::get(&full_url)
        .header("X-Session-Id", &session_id)
        .header("X-Tenant-Id", &tenant_id)
        .send()
        .await
        .map_err(ApiError::from)?;

    if !response.ok() {
        return Err(ApiError::Http(response.status(), "History 拉取失败".into()));
    }

    response.json::<Vec<ChatMessage>>().await.map_err(ApiError::from)
}

use wasm_streams::ReadableStream;
use futures::StreamExt;
use js_sys::Uint8Array;
use wasm_bindgen::JsCast;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub provider: String,
    #[serde(rename = "tools_support")]
    pub tools_support: bool,
    pub priority: i32,
    #[serde(default)]
    pub is_available: bool,
    #[serde(default)]
    pub status_msg: String,
}

pub async fn get_models() -> Result<Vec<ModelInfo>, String> {
    get_internal("/agent/models").await.map_err(legacy_error)
}

pub async fn post_chat_stream(
    message: &str,
    model_id: Option<String>,
) -> Result<impl futures::Stream<Item = Result<String, String>>, String> {
    let full_url = format!("{}/agent/chat", BASE_URL);

    // 构造 JSON 报文以支持参数扩展
    let body_json = json!({
        "input": message,
        "modelId": model_id
    });

    let session_id = storage_api::get_or_create_session_id();
    let tenant_id = storage_api::get_tenant_id();
    web_sys::console::log_1(&format!(">>> [DEBUG] API 调用开始，当前 Session ID: {}, Tenant ID: {}", session_id, tenant_id).into());

    let response = Request::post(&full_url)
        .header("Content-Type", "application/json")
        .header("X-Session-Id", &session_id)
        .header("X-Tenant-Id", &tenant_id)
        .json(&body_json)
        .map_err(|e| legacy_error(ApiError::from(e)))?
        .send()
        .await
        .map_err(|e| legacy_error(ApiError::from(e)))?;

    if !response.ok() {
        return Err(legacy_error(ApiError::Http(response.status(), "Chat failed".into())));
    }

    let body = response
        .body()
        .ok_or_else(|| legacy_error(ApiError::Other("No body in response".into())))?;
    let stream = ReadableStream::from_raw(body.unchecked_into())
        .into_stream()
        .map(|result| {
            result
                .map(|js_val| {
                    let uint8_array = Uint8Array::new(&js_val);
                    let vec = uint8_array.to_vec();
                    String::from_utf8_lossy(&vec).into_owned()
                })
                .map_err(|e| legacy_error(ApiError::Other(format!("{:?}", e))))
        });

    Ok(stream)
}

/// [Legal Agent] 指定会话 ID 的流式对话（法律辩护页面使用独立会话，避免与稽核助手历史混淆）
pub async fn post_chat_stream_with_session(
    message: &str,
    model_id: Option<String>,
    session_id: &str,
) -> Result<impl futures::Stream<Item = Result<String, String>>, String> {
    let full_url = format!("{}/agent/chat", BASE_URL);
    let body_json = json!({ "input": message, "modelId": model_id });
    let tenant_id = storage_api::get_tenant_id();

    let response = Request::post(&full_url)
        .header("Content-Type", "application/json")
        .header("X-Session-Id", session_id)
        .header("X-Tenant-Id", &tenant_id)
        .json(&body_json)
        .map_err(|e| legacy_error(ApiError::from(e)))?
        .send()
        .await
        .map_err(|e| legacy_error(ApiError::from(e)))?;

    if !response.ok() {
        return Err(legacy_error(ApiError::Http(response.status(), "Legal chat failed".into())));
    }

    let body = response
        .body()
        .ok_or_else(|| legacy_error(ApiError::Other("No body in response".into())))?;
    let stream = ReadableStream::from_raw(body.unchecked_into())
        .into_stream()
        .map(|result| {
            result
                .map(|js_val| String::from_utf8_lossy(&Uint8Array::new(&js_val).to_vec()).into_owned())
                .map_err(|e| legacy_error(ApiError::Other(format!("{:?}", e))))
        });
    Ok(stream)
}

pub async fn update_state(findings: &str) -> Result<(), String> {
    let body = json!({ "findings": [findings] });

    let _: serde_json::Value = post_internal::<_, serde_json::Value>("/agent/update_state", &body)
        .await
        .map_err(legacy_error)?;
    web_sys::console::log_1(&"State update successful".into());
    Ok(())
}

pub async fn fork_session(source: &str, target: &str) -> Result<String, String> {
    let body = json!({
        "sourceSessionId": source,
        "targetSessionId": target
    });

    let res: serde_json::Value = post_internal("/agent/fork", &body)
        .await
        .map_err(legacy_error)?;
    Ok(res["targetSession"]
        .as_str()
        .unwrap_or(target)
        .to_string())
}

// [V4.8.0] 可视化工具链 API

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ModelMetrics {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub daily_used: u64,
    pub daily_quota: u64,
    pub usage_pct: f64,
    pub estimated_cost: f64,
    pub lifetime_tokens: u64,
    // [V4.9.6] Google billing dimensions
    #[serde(default)] pub daily_requests: u64,
    #[serde(default)] pub rpd_limit: u64,
    #[serde(default)] pub current_rpm: u64,
    #[serde(default)] pub rpm_limit: u64,
    #[serde(default)] pub current_tpm: u64,
    #[serde(default)] pub tpm_limit: u64,
    #[serde(default)] pub remaining_tokens: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MetricsResponse {
    pub date: Option<String>,
    #[serde(default)] pub current_minute: Option<String>,
    pub models: Vec<ModelMetrics>,
    pub total_daily_tokens: u64,
    pub total_lifetime_tokens: u64,
    #[serde(default)] pub total_daily_requests: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TraceNode {
    pub node: String,
    pub duration_ms: Option<u64>,
    pub status: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TraceResponse {
    #[serde(default)] pub total_nodes: u32,
    #[serde(default)] pub total_ms: u64,
    #[serde(default)] pub nodes: Vec<TraceNode>,
    #[serde(default)] pub status: Option<String>,
    #[serde(default)] pub message: Option<String>,
}

pub async fn get_metrics() -> Result<MetricsResponse, String> {
    get("/agent/statistics").await
}

pub async fn get_trace() -> Result<TraceResponse, String> {
    get("/agent/trajectory").await
}

pub async fn probe_models() -> Result<serde_json::Value, String> {
    post("/agent/models/probe", &json!({})).await
}

// [V4.9.6] MemPalace 证据图谱 API

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EvidenceNode {
    pub id: String,
    pub name: String,
    pub category: u32,
    pub value: f64,
    #[serde(rename = "symbolSize", default)] pub symbol_size: f64,
    #[serde(default)] pub tooltip: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EvidenceEdge {
    pub source: String,
    pub target: String,
    #[serde(default)] pub label: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EvidenceGraph {
    pub nodes: Vec<EvidenceNode>,
    pub edges: Vec<EvidenceEdge>,
    pub total: u32,
    #[serde(default)] pub message: Option<String>,
}

pub async fn get_palace_graph() -> Result<EvidenceGraph, String> {
    get("/palace/graph").await
}

// [V4.9.6] MemPalace 时间轴 API

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MemoryEvent {
    pub ts: String,
    pub node: String,
    pub event: String,
    pub finding: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TimelineResponse {
    pub session_id: String,
    pub events: Vec<MemoryEvent>,
    #[serde(default)] pub error: Option<String>,
}

pub async fn get_memory_timeline(session_id: &str) -> Result<TimelineResponse, String> {
    get(&format!("/palace/timeline?session_id={}", session_id)).await
}

// [V4.9.6] MemPalace 记忆冲突 API

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConflictItem {
    pub id: String,
    pub item_a: String,
    pub item_b: String,
    pub description: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConflictResponse {
    pub conflicts: Vec<ConflictItem>,
}

pub async fn get_conflicts() -> Result<ConflictResponse, String> {
    get("/palace/conflicts").await
}

pub async fn resolve_conflict(finding_a: &str, finding_b: &str, keep_a: bool, keep_b: bool) -> Result<(), String> {
    let body = json!({
        "finding_a": finding_a,
        "finding_b": finding_b,
        "keep_a": keep_a,
        "keep_b": keep_b
    });
    let _: serde_json::Value = post("/palace/conflicts/resolve", &body).await?;
    Ok(())
}

// === Migrated Operations & Monitoring APIs ===

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UsageNode {
    pub id: String,
    pub provider: String,
    pub tier: i32,
    #[serde(default)]
    pub weight: Option<i32>,
    pub status: String,
    pub daily_tokens: u64,
    pub daily_requests: u64,
    pub total_tokens: u64,
    pub daily_quota: u64,
    pub quota_pct: f64,
    pub cost_usd: f64,
    pub stability: u32,
    pub avg_latency_ms: u32,
    pub burnout_rounds: serde_json::Value,
    pub last_error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UsageStatsData {
    pub timestamp: String,
    pub today: String,
    pub total_daily_tokens: u64,
    pub total_daily_cost_usd: f64,
    pub active_nodes: u32,
    pub blacklisted_nodes: u32,
    pub nodes: Vec<UsageNode>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UsageStatsResponse {
    pub ok: bool,
    pub data: UsageStatsData,
}

pub async fn get_usage_stats() -> Result<UsageStatsResponse, String> {
    get("/api/usage/stats").await
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EvalAggregateMetrics {
    pub total_cases: u32,
    pub passed_cases: u32,
    pub task_completion_rate: f64,
    pub tool_calls_total: u32,
    pub tool_first_pass_rate: Option<f64>,
    pub tool_final_success_rate: Option<f64>,
    pub tool_heal_rate: Option<f64>,
    pub e2e_avg_ms: f64,
    pub hallucination_rate: f64,
    pub numeric_hallucination_rate: f64,
    pub citation_hallucination_rate: f64,
    pub total_tokens: u64,
    pub total_cost_usd: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EvalRunSummaryItem {
    pub run_id: String,
    pub suite_name: String,
    pub mode: String,
    pub dataset_path: String,
    pub created_at: String,
    pub gate_passed: bool,
    pub summary: EvalAggregateMetrics,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EvalRunsData {
    pub runs: Vec<EvalRunSummaryItem>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EvalRunsResponse {
    pub ok: bool,
    pub data: EvalRunsData,
}

pub async fn get_eval_runs(limit: usize) -> Result<EvalRunsResponse, String> {
    get(&format!("/api/eval/runs?limit={}", limit)).await
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SimpleOkMessageResponse {
    pub ok: bool,
    pub message: String,
}

pub async fn reset_blacklists() -> Result<SimpleOkMessageResponse, String> {
    post("/api/usage/reset-blacklists", &json!({})).await
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct L0WorkingStats {
    pub active: usize,
    pub expired_pending_gc: usize,
    pub backend: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct LayerStatus {
    pub status: String,
    pub backend: String,
    #[serde(default)]
    pub total_items: Option<usize>,
    #[serde(default)]
    pub hits: Option<usize>,
    #[serde(default)]
    pub misses: Option<usize>,
    #[serde(default)]
    pub hit_rate: Option<f64>,
    #[serde(default)]
    pub storage_size_bytes: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MemoryLayers {
    pub l0_working: L0WorkingStats,
    pub l1_semantic: LayerStatus,
    pub l2_episodic: LayerStatus,
    pub l3_perceptual: LayerStatus,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InfraStatus {
    pub redis: String,
    pub tenant_shards: usize,
    pub model_mode: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MemoryStatsData {
    pub memory_mode: String,
    pub layers: MemoryLayers,
    pub infrastructure: InfraStatus,
    pub timestamp: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MemoryStatsResponse {
    pub ok: bool,
    pub data: MemoryStatsData,
}

pub async fn get_memory_stats() -> Result<MemoryStatsResponse, String> {
    get("/api/memory/stats").await
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GCReport {
    pub importance_evicted: usize,
    pub time_evicted: usize,
    pub l0_expired: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GCResponse {
    pub ok: bool,
    pub report: Option<GCReport>,
    pub error: Option<String>,
}

pub async fn trigger_memory_gc(strategy: &str, threshold: f64, max_age_days: u32) -> Result<GCResponse, String> {
    post(&format!("/api/memory/forget?strategy={}&threshold={}&max_age_days={}", strategy, threshold, max_age_days), &json!({})).await
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PromptInfo {
    pub id: String,
    pub version: String,
    pub description: String,
    pub variables: Vec<String>,
    #[serde(rename = "has_messages_placeholder", default)]
    pub has_messages_placeholder: bool,
    #[serde(rename = "human_suffix")]
    pub human_suffix: Option<String>,
    #[serde(rename = "content_hash")]
    pub content_hash: String,
    #[serde(rename = "history_count")]
    pub history_count: usize,
    #[serde(rename = "last_modified")]
    pub last_modified: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PromptListResponse {
    pub ok: bool,
    pub prompts: Vec<PromptInfo>,
}

pub async fn get_prompts_list() -> Result<PromptListResponse, String> {
    get("/api/prompts/list").await
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PromptDetail {
    pub id: String,
    pub version: String,
    pub description: String,
    pub variables: Vec<String>,
    #[serde(rename = "has_messages_placeholder", default)]
    pub has_messages_placeholder: bool,
    #[serde(rename = "system_template")]
    pub system_template: String,
    #[serde(rename = "human_suffix")]
    pub human_suffix: Option<String>,
    #[serde(rename = "content_hash")]
    pub content_hash: String,
    #[serde(rename = "last_modified")]
    pub last_modified: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PromptDetailResponse {
    pub ok: bool,
    pub data: PromptDetail,
}

pub async fn get_prompt_details(prompt_id: &str) -> Result<PromptDetailResponse, String> {
    get(&format!("/api/prompts/{}/details", prompt_id)).await
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PromptHistoryItem {
    pub id: String,
    pub version: String,
    pub description: String,
    pub variables: Vec<String>,
    #[serde(rename = "has_messages_placeholder", default)]
    pub has_messages_placeholder: bool,
    #[serde(rename = "system_template")]
    pub system_template: String,
    #[serde(rename = "human_suffix")]
    pub human_suffix: Option<String>,
    #[serde(rename = "last_modified")]
    pub last_modified: String,
    #[serde(rename = "file_size")]
    pub file_size: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PromptHistoryResponse {
    pub ok: bool,
    pub history: Vec<PromptHistoryItem>,
}

pub async fn get_prompt_history(prompt_id: &str) -> Result<PromptHistoryResponse, String> {
    get(&format!("/api/prompts/{}/history", prompt_id)).await
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PromptSaveRequest {
    #[serde(rename = "prompt_id")]
    pub prompt_id: String,
    pub version: String,
    pub description: String,
    #[serde(rename = "system_template")]
    pub system_template: String,
    pub variables: Vec<String>,
    #[serde(rename = "has_messages_placeholder")]
    pub has_messages_placeholder: bool,
    #[serde(rename = "human_suffix")]
    pub human_suffix: Option<String>,
}

pub async fn save_prompt(req: &PromptSaveRequest) -> Result<PromptSaveResponse, String> {
    post("/api/prompts/save", req).await
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PromptSaveResponse {
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PromptRollbackRequest {
    #[serde(rename = "prompt_id")]
    pub prompt_id: String,
    #[serde(rename = "target_version")]
    pub target_version: String,
}

pub async fn rollback_prompt(req: &PromptRollbackRequest) -> Result<PromptSaveResponse, String> {
    post("/api/prompts/rollback", req).await
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PromptCompareResponse {
    pub ok: bool,
    #[serde(rename = "prompt_id")]
    pub prompt_id: String,
    #[serde(rename = "version_a")]
    pub version_a: String,
    #[serde(rename = "version_b")]
    pub version_b: String,
    #[serde(rename = "template_a")]
    pub template_a: String,
    #[serde(rename = "template_b")]
    pub template_b: String,
    #[serde(rename = "desc_a")]
    pub desc_a: String,
    #[serde(rename = "desc_b")]
    pub desc_b: String,
}

pub async fn compare_prompts(prompt_id: &str, version_a: &str, version_b: &str) -> Result<PromptCompareResponse, String> {
    get(&format!("/api/prompts/compare?prompt_id={}&version_a={}&version_b={}", prompt_id, version_a, version_b)).await
}

// ==================== 稽查初核与处罚任务 API Gateway ====================

use crate::api::models::{InspectionTask, InspectionTasksReq, InspPrecheckReq, PageResult, PageVO, ViewInspTaskDTO, WrapperResponse};

/// 获取线索初核任务分页列表
pub async fn get_inspection_tasks_page(
    req: &PageVO<InspectionTasksReq>,
) -> Result<PageResult<InspectionTask>, String> {
    let resp: WrapperResponse<PageResult<InspectionTask>> = post("/insp/tasks/page", req).await?;
    resp.data.ok_or_else(|| "响应数据为空".to_string())
}

/// 提交初审预检结果
pub async fn submit_task_precheck(
    req: &InspPrecheckReq,
) -> Result<bool, String> {
    let resp: WrapperResponse<bool> = post("/insp/tasks/precheck", req).await?;
    Ok(resp.data.unwrap_or(false))
}

/// 获取行政处罚阶段任务分页列表
pub async fn get_punish_tasks_page(
    req: &PageVO<InspectionTasksReq>,
) -> Result<PageResult<InspectionTask>, String> {
    let resp: WrapperResponse<PageResult<InspectionTask>> = post("/taskpunish/page", req).await?;
    resp.data.ok_or_else(|| "响应数据为空".to_string())
}

/// 获取台账任务视图分页列表
pub async fn get_ledger_tasks_page(
    req: &PageVO<InspectionTasksReq>,
) -> Result<PageResult<ViewInspTaskDTO>, String> {
    let resp: WrapperResponse<PageResult<ViewInspTaskDTO>> = post("/taskpunish/page", req).await?;
    resp.data.ok_or_else(|| "响应数据为空".to_string())
}

// ==================== 历史对话会话管理 API (/agent/sessions) ====================

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct SessionSummary {
    pub session_id: String,
    pub title: String,
    pub last_message_preview: String,
    pub message_count: usize,
    pub updated_at: String,
    pub pinned: bool,
    pub domain: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct SessionListData {
    pub items: Vec<SessionSummary>,
    pub total: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct SessionDetailData {
    pub session_id: String,
    pub title: String,
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct ApiEnvelope<T> {
    pub ok: bool,
    pub data: Option<T>,
}

/// 分页拉取当前租户的历史会话列表
pub async fn list_sessions(domain: Option<&str>) -> Result<Vec<SessionSummary>, String> {
    let url = match domain {
        Some(d) if !d.is_empty() => format!("/agent/sessions?limit=50&domain={}", d),
        _ => "/agent/sessions?limit=50".to_string(),
    };
    let env: ApiEnvelope<SessionListData> = get(&url).await?;
    Ok(env.data.map(|d| d.items).unwrap_or_default())
}

/// 拉取指定会话的完整历史消息
pub async fn get_session_messages(session_id: &str) -> Result<Vec<ChatMessage>, String> {
    let url = format!("/agent/sessions/{}", session_id);
    let env: ApiEnvelope<SessionDetailData> = get(&url).await?;
    Ok(env.data.map(|d| d.messages).unwrap_or_default())
}

/// 删除指定历史会话
pub async fn delete_session(session_id: &str) -> Result<(), String> {
    let full_url = format!("{}/agent/sessions/{}", BASE_URL, session_id);
    let tenant_id = storage_api::get_tenant_id();
    let response = Request::delete(&full_url)
        .header("X-Tenant-Id", &tenant_id)
        .send()
        .await
        .map_err(|e| legacy_error(ApiError::from(e)))?;

    if !response.ok() {
        return Err(legacy_error(ApiError::Http(
            response.status(),
            format!("DELETE /agent/sessions/{} 失败", session_id),
        )));
    }
    Ok(())
}

// ==================== 引文溯源详情 API (/agent/citations/{id}) ====================

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct CitationDetail {
    pub citation_id: String,
    pub source_type: String,
    pub source_doc: String,
    pub section_path: String,
    pub page_num: Option<u32>,
    pub law_title: String,
    pub article_num: String,
    pub snippet: String,
    pub content_hash: String,
    pub page_context: Option<String>,
    pub source_file: Option<String>,
    pub file_url: Option<String>,
}

/// 按 citation_id 拉取完整法规/文档引文原文摘录与页上下文
pub async fn get_citation_detail(citation_id: &str) -> Result<CitationDetail, String> {
    let url = format!("/agent/citations/{}", citation_id);
    let env: ApiEnvelope<CitationDetail> = get(&url).await?;
    env.data.ok_or_else(|| "未找到该引文溯源记录".to_string())
}
