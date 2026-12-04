use leptos::*;
use std::time::Duration;

/// Toast 类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Warning,
    Error,
    Info,
}

impl ToastKind {
    fn icon(&self) -> &'static str {
        match self {
            Self::Success => "✓",
            Self::Warning => "⚠",
            Self::Error => "✕",
            Self::Info => "ℹ",
        }
    }
    fn color(&self) -> &'static str {
        match self {
            Self::Success => "#67c23a",
            Self::Warning => "#e6a23c",
            Self::Error => "#f56c6c",
            Self::Info => "#409eff",
        }
    }
}

/// 全局 Toast 上下文
///
/// 通过 `use_context::<ToastContext>()` 获取，调用 `show` 信号发送 Toast。
/// 在 App 根节点用 `<ToastProvider>` 包裹一次即可。
#[derive(Clone, Copy)]
pub struct ToastContext {
    pub show: WriteSignal<Option<(ToastKind, String)>>,
}

/// 提供 Toast 上下文（在 App 根节点调用一次）
#[component]
pub fn ToastProvider(children: Children) -> impl IntoView {
    let (toast, set_toast) = create_signal(None::<(ToastKind, String)>);

    provide_context(ToastContext { show: set_toast });

    view! {
        {children()}
        <div class="toast-container" style="
            position: fixed; top: 24px; left: 50%; transform: translateX(-50%);
            z-index: 99999; pointer-events: none;
        ">
            {move || toast.get().map(|(kind, msg)| {
                let color = kind.color();
                let icon = kind.icon();
                // 3 秒后自动消失
                set_timeout(
                    move || set_toast.set(None),
                    Duration::from_secs(3),
                );
                view! {
                    <div style=format!(
                        "background: white; border-left: 4px solid {}; padding: 12px 20px;
                         border-radius: 6px; box-shadow: 0 4px 16px rgba(0,0,0,0.15);
                         display: flex; align-items: center; gap: 10px; min-width: 280px;
                         font-size: 14px; animation: toast-in 0.3s ease;",
                        color
                    )>
                        <span style=format!("color: {}; font-weight: bold; font-size: 16px;", color)>
                            {icon}
                        </span>
                        <span style="color: #303133;">{msg}</span>
                    </div>
                }
            })}
        </div>
        <style>
            r#"@keyframes toast-in {
                from { opacity: 0; transform: translateY(-20px); }
                to { opacity: 1; transform: translateY(0); }
            }"#
        </style>
    }
}

/// 便捷调用函数：成功 Toast
pub fn toast_success(msg: impl Into<String>) {
    if let Some(ctx) = use_context::<ToastContext>() {
        ctx.show.set(Some((ToastKind::Success, msg.into())));
    }
}

/// 便捷调用函数：错误 Toast
pub fn toast_error(msg: impl Into<String>) {
    if let Some(ctx) = use_context::<ToastContext>() {
        ctx.show.set(Some((ToastKind::Error, msg.into())));
    }
}

/// 便捷调用函数：警告 Toast
pub fn toast_warning(msg: impl Into<String>) {
    if let Some(ctx) = use_context::<ToastContext>() {
        ctx.show.set(Some((ToastKind::Warning, msg.into())));
    }
}

/// 便捷调用函数：信息 Toast
pub fn toast_info(msg: impl Into<String>) {
    if let Some(ctx) = use_context::<ToastContext>() {
        ctx.show.set(Some((ToastKind::Info, msg.into())));
    }
}
