use serde::{Serialize, Deserialize};

/// 统一 API 错误类型，替代原先的 Result<T, String>
///
/// 设计目标：
/// 1. 保留错误分类信息，便于上层精准匹配（替代字符串 contains 判断）
/// 2. 隐私模式 / localStorage 禁用时不 panic，而是返回 Storage 错误
/// 3. 业务层错误携带 code，支持前端按错误码分发处理
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApiError {
    /// 网络层错误（fetch 失败、CORS、超时）
    Network(String),
    /// HTTP 非 2xx 响应（携带状态码与响应体摘要）
    Http(u16, String),
    /// 响应体反序列化失败
    Deserialize(String),
    /// localStorage 不可用（隐私模式、权限拒绝等）
    Storage(String),
    /// 业务层错误（WrapperResponse.code != 0）
    Business(i32, String),
    /// 其他
    Other(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Network(msg) => write!(f, "网络异常: {}", msg),
            Self::Http(code, msg) => write!(f, "HTTP {}: {}", code, msg),
            Self::Deserialize(msg) => write!(f, "数据解析失败: {}", msg),
            Self::Storage(msg) => write!(f, "存储不可用: {}", msg),
            Self::Business(code, msg) => write!(f, "业务错误[{}]: {}", code, msg),
            Self::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for ApiError {}

impl From<gloo_net::Error> for ApiError {
    fn from(e: gloo_net::Error) -> Self {
        Self::Network(e.to_string())
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(e: serde_json::Error) -> Self {
        Self::Deserialize(e.to_string())
    }
}

/// 便捷类型别名
pub type ApiResult<T> = Result<T, ApiError>;

/// 根据错误特征推断是否可重试
///
/// 网络层错误以及 502/503/504 通常属于瞬时故障，适合自动重试。
pub fn is_retryable(err: &ApiError) -> bool {
    matches!(
        err,
        ApiError::Network(_) | ApiError::Http(502 | 503 | 504, _)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_retryable_network() {
        assert!(is_retryable(&ApiError::Network("fetch failed".into())));
    }

    #[test]
    fn test_is_retryable_transient_http_statuses() {
        assert!(is_retryable(&ApiError::Http(502, "bad gateway".into())));
        assert!(is_retryable(&ApiError::Http(503, "unavailable".into())));
        assert!(is_retryable(&ApiError::Http(504, "timeout".into())));
    }

    #[test]
    fn test_is_retryable_permanent_errors() {
        // 500 是服务端逻辑错误，不应盲目重试
        assert!(!is_retryable(&ApiError::Http(500, "boom".into())));
        assert!(!is_retryable(&ApiError::Http(403, "forbidden".into())));
        assert!(!is_retryable(&ApiError::Http(404, "not found".into())));
        assert!(!is_retryable(&ApiError::Deserialize("bad json".into())));
        assert!(!is_retryable(&ApiError::Storage("no storage".into())));
        assert!(!is_retryable(&ApiError::Business(1001, "quota".into())));
        assert!(!is_retryable(&ApiError::Other("misc".into())));
    }

    #[test]
    fn test_display_formatting() {
        assert_eq!(
            ApiError::Network("超时".to_string()).to_string(),
            "网络异常: 超时"
        );
        assert_eq!(
            ApiError::Http(403, "forbidden".to_string()).to_string(),
            "HTTP 403: forbidden"
        );
        assert_eq!(
            ApiError::Business(1001, "额度不足".to_string()).to_string(),
            "业务错误[1001]: 额度不足"
        );
        assert_eq!(ApiError::Other("直接文本".to_string()).to_string(), "直接文本");
    }

    #[test]
    fn test_from_serde_error_preserves_message() {
        let err: ApiError = serde_json::from_str::<String>("not a string").unwrap_err().into();
        assert!(matches!(err, ApiError::Deserialize(_)));
        assert!(err.to_string().contains("数据解析失败"));
    }
}
