//! Dashboard top-row summary statistics cards

use leptos::*;
use crate::api::client::MetricsResponse;
use crate::utils::format::format_tokens;

#[component]
pub fn DashboardKpiCards(
    metrics_res: Resource<usize, Result<MetricsResponse, String>>,
) -> impl IntoView {
    view! {
        <Transition fallback=move || view! { <div style="color: #909399;">"加载指标中..."</div> }>
            {move || metrics_res.get().map(|res| match res {
                Ok(m) => {
                    let total_daily = m.total_daily_tokens;
                    let total_lifetime = m.total_lifetime_tokens;
                    let total_cost: f64 = m.models.iter().map(|x| x.estimated_cost).sum();
                    let model_count = m.models.len();
                    let total_requests = m.total_daily_requests;

                    view! {
                        <div class="dashboard-grid">
                            <div class="stat-widget" style="border-left: 4px solid #1890ff;">
                                <div class="stat-label">"今日 Token 消耗"</div>
                                <div class="stat-value" style="color: #1890ff;">{format_tokens(total_daily)}</div>
                            </div>
                            <div class="stat-widget" style="border-left: 4px solid #52c41a;">
                                <div class="stat-label">"累计 Token 总量"</div>
                                <div class="stat-value" style="color: #52c41a;">{format_tokens(total_lifetime)}</div>
                            </div>
                            <div class="stat-widget" style="border-left: 4px solid #faad14;">
                                <div class="stat-label">"今日预估成本"</div>
                                <div class="stat-value" style="color: #faad14;">{format!("¥ {:.4}", total_cost)}</div>
                            </div>
                            <div class="stat-widget" style="border-left: 4px solid #13c2c2;">
                                <div class="stat-label">"今日调用次数 (RPD)"</div>
                                <div class="stat-value" style="color: #13c2c2;">{total_requests.to_string()}</div>
                            </div>
                            <div class="stat-widget" style="border-left: 4px solid #722ed1;">
                                <div class="stat-label">"并网模型数"</div>
                                <div class="stat-value" style="color: #722ed1;">{model_count.to_string()}</div>
                            </div>
                        </div>
                    }.into_view()
                },
                Err(e) => view! { <div style="color: #f5222d;">{format!("指标加载失败: {}", e)}</div> }.into_view()
            })}
        </Transition>
    }
}
