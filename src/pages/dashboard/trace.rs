//! Right-side reasoning trajectory and OpenTelemetry execution trace panel

use leptos::*;
use crate::api::client::TraceResponse;

#[component]
pub fn ReasoningTracePanel(
    trace_res: Resource<usize, Result<TraceResponse, String>>,
) -> impl IntoView {
    view! {
        <div class="card" style="padding: 0;">
            <div style="padding: 16px 24px; border-bottom: 1px solid #f0f0f0; font-weight: 600; font-size: 15px;">
                "最近推演轨迹"
            </div>
            <Transition fallback=move || view! { <div style="padding: 24px; color: #909399;">"等待推演数据..."</div> }>
                {move || trace_res.get().map(|res| match res {
                    Ok(t) => {
                        if let Some(status) = &t.status {
                            if status == "deprecated" {
                                let msg = t.message.clone().unwrap_or_else(|| "轨迹已迁移至 Phoenix OpenTelemetry，请在控制台查看".to_string());
                                return view! { <div style="padding: 24px; color: #909399; text-align: center; font-style: italic;">{msg}</div> }.into_view();
                            }
                        }
                        if t.total_nodes == 0 {
                            return view! { <div style="padding: 24px; color: #909399; text-align: center;">"暂无推演记录，请先发起一次稽核查询"</div> }.into_view();
                        }
                        let total_ms = t.total_ms;
                        view! {
                            <div style="padding: 16px 24px;">
                                <div style="display: flex; justify-content: space-between; margin-bottom: 16px; font-size: 13px;">
                                    <span style="color: #606266;">"执行节点: " <strong>{t.total_nodes.to_string()}</strong></span>
                                    <span style="color: #1890ff; font-weight: 600;">{format!("总耗时: {}ms", total_ms)}</span>
                                </div>
                                <div style="display: flex; flex-direction: column; gap: 8px;">
                                    {t.nodes.into_iter().map(|n| {
                                        let dur = n.duration_ms.unwrap_or(0);
                                        let pct = if total_ms > 0 { dur as f64 / total_ms as f64 * 100.0 } else { 0.0 };
                                        let (color, icon) = match n.node.as_str() {
                                            "SUPERVISOR" => ("#1890ff", "🎯"),
                                            "DATA_EXPERT" => ("#f59e0b", "🔍"),
                                            "AUDITOR" => ("#ef4444", "⚖️"),
                                            "FINANCIAL_EXPERT" => ("#22c55e", "💰"),
                                            "TOOLS" | "TOOL" => ("#8b5cf6", "🔧"),
                                            _ => ("#64748b", "⚙️"),
                                        };
                                        let status_badge = match n.status.as_str() {
                                            "success" | "completed" => "✓",
                                            "running" => "⏳",
                                            "breaker" => "🛑",
                                            _ => "?",
                                        };
                                        view! {
                                            <div style="display: flex; align-items: center; gap: 10px; padding: 8px 12px; background: #fafafa; border-radius: 6px; border-left: 3px solid; border-color: {color};">
                                                <span style="font-size: 16px;">{icon}</span>
                                                <div style="flex: 1;">
                                                    <div style="font-size: 13px; font-weight: 600; color: #303133;">{n.node.clone()}</div>
                                                    <div style="height: 4px; background: #e5e7eb; border-radius: 2px; margin-top: 4px;">
                                                        <div style={format!("width: {}%; height: 100%; background: {}; border-radius: 2px; transition: width 0.4s;", pct.min(100.0), color)}></div>
                                                    </div>
                                                </div>
                                                <span style="font-size: 12px; color: #909399; font-family: monospace; min-width: 60px; text-align: right;">{format!("{}ms", dur)}</span>
                                                <span style="font-size: 14px;">{status_badge}</span>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }.into_view()
                    },
                    Err(_) => view! { <div style="padding: 24px; color: #f5222d;">"轨迹加载失败"</div> }.into_view()
                })}
            </Transition>
        </div>
    }
}
