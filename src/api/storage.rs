use crate::api::error::{ApiError, ApiResult};

/// 安全访问 localStorage 的封装
///
/// 关键改进：
/// 1. 窗口/Storage 访问失败时返回 Err 而非 unwrap 产生 panic
/// 2. 隐私模式（localStorage 不可用）时，使用内存态降级策略确保使用体验不中断
use web_sys::Storage as WebStorage;

/// 获取 web_sys::Storage 实例
///
/// 返回 Err 表示 localStorage 不可用（隐私模式、权限拒绝、被禁用等）
fn get_storage() -> ApiResult<WebStorage> {
    let win = web_sys::window()
        .ok_or_else(|| ApiError::Storage("window 不可用".into()))?;
    win.local_storage()
        .map_err(|e| ApiError::Storage(format!("localStorage 访问被拒: {:?}", e)))?
        .ok_or_else(|| ApiError::Storage("localStorage 不存在（可能处于隐私模式）".into()))
}

/// 从 localStorage 安全读取字符串值
///
/// 返回：Err 表示前端存储层出现问题（隐私模式、权限拒绝等），Ok(Some) 表示读取到值，
/// Ok(None) 表示键不存在（常见情况，业务层应容错处理）
pub fn get_item(key: &str) -> ApiResult<Option<String>> {
    let storage = get_storage()?;
    storage
        .get_item(key)
        .map_err(|e| ApiError::Storage(format!("读取键 {} 失败: {:?}", key, e)))
}

/// 安全写入 localStorage 字符串值
pub fn set_item(key: &str, val: &str) -> ApiResult<()> {
    let storage = get_storage()?;
    storage
        .set_item(key, val)
        .map_err(|e| ApiError::Storage(format!("写入键 {} 失败: {:?}", key, e)))
}

/// 读取或创建 session ID（带隐私模式降级策略）
///
/// 降级策略：
/// 1. 优先从 localStorage 读取，若存在且非空则返回
/// 2. 隐私模式或读取失败时，生成唯一的内存态 session ID（尝试持久化但忽略失败）
pub fn get_or_create_session_id() -> String {
    match get_item("hsa_session_id") {
        Ok(Some(id)) if !id.is_empty() => id,
        _ => {
            let new_id = format!(
                "S-{}-{}",
                js_sys::Date::now() as u64,
                uuid::Uuid::new_v4()
            );
            // 尝试持久化，失败则忽略（内存降级）
            let _ = set_item("hsa_session_id", &new_id);
            new_id
        }
    }
}

/// 重置 session ID（用于"新对话"功能）
pub fn reset_session_id() -> String {
    let new_id = format!(
        "S-{}-{}",
        js_sys::Date::now() as u64,
        uuid::Uuid::new_v4()
    );
    let _ = set_item("hsa_session_id", &new_id);
    new_id
}

/// 显式切换当前活跃 session ID（用于从历史列表切换会话）
pub fn set_session_id(id: &str) {
    if !id.is_empty() {
        let _ = set_item("hsa_session_id", id);
    }
}

/// 租户 ID 存储封装（替代原 client.rs 中的直接 unwrap 链）
///
/// 始终返回有效字符串：读取失败时降级为 "default"
pub fn get_tenant_id() -> String {
    get_item("hsa_tenant_id")
        .ok()
        .flatten()
        .unwrap_or_else(|| "default".to_string())
}

pub fn set_tenant_id(id: &str) -> ApiResult<()> {
    set_item("hsa_tenant_id", id)
}

/// 读取初始租户 ID（用于应用启动时的 TenantContext 初始化）
pub fn get_initial_tenant() -> String {
    get_tenant_id()
}
