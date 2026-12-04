//! DashboardPage orchestrator component

use leptos::*;
use leptos_router::A;
use super::kpi::DashboardKpiCards;
use super::table::ModelMetricsTable;
use super::trace::ReasoningTracePanel;

#[component]
pub fn DashboardPage() -> impl IntoView {
    let (refresh_trigger, set_refresh_trigger) = create_signal(0);
    let (probing, set_probing) = create_signal(false);

    // 实时拉取后端指标与推演轨迹
    let metrics_res = create_resource(
        move || refresh_trigger.get(),
        |_| async { crate::api::client::get_metrics().await }
    );
    let trace_res = create_resource(
        move || refresh_trigger.get(),
        |_| async { crate::api::client::get_trace().await }
    );

    // 自动刷新：每 8 秒重新拉取
    let refresh_interval = set_interval_with_handle(
        move || {
            set_refresh_trigger.update(|n| *n += 1);
        },
        std::time::Duration::from_secs(8),
    );

    on_cleanup(move || {
        if let Ok(handle) = refresh_interval {
            handle.clear();
        }
    });

    // 算力体检 Action
    let on_probe = move |_| {
        set_probing.set(true);
        spawn_local(async move {
            let _ = crate::api::client::probe_models().await;
            set_probing.set(false);
            set_refresh_trigger.update(|n| *n += 1);
        });
    };

    view! {
        <div class="page-container" style="padding: 24px; background: #f0f2f5;">
            <header class="page-header" style="background: transparent; border: none; padding: 0 0 20px 0; display: flex; justify-content: space-between; align-items: center;">
                <div>
                    <h2 style="font-size: 22px; font-weight: 700; color: #1a1a1a; margin: 0;">"稽核业务数据概览"</h2>
                    <p style="font-size: 13px; color: #909399; margin: 4px 0 0 0;">"实时算力消耗与推演轨迹监控"</p>
                </div>
                <div style="display: flex; align-items: center; gap: 16px;">
                    // Memory Timeline 跳转按钮
                    <A href="/memory-auditor" attr:style="display: inline-flex; align-items: center; gap: 8px; padding: 8px 16px; background: white; color: #606266; border: 1px solid #dcdfe6; border-radius: 6px; font-size: 13px; font-weight: 600; text-decoration: none; box-shadow: 0 1px 4px rgba(0,0,0,0.05); transition: all 0.2s;">
                        <span>"⏳"</span>
                        <span>"记忆时间轴"</span>
                    </A>
                    // MemPalace 跳转按钮
                    <A href="/palace" attr:style="display: inline-flex; align-items: center; gap: 8px; padding: 8px 16px; background: linear-gradient(135deg, #0ea5e9, #3b82f6); color: white; border-radius: 6px; font-size: 13px; font-weight: 600; text-decoration: none; box-shadow: 0 2px 8px rgba(14,165,233,0.4);">
                        <span>"🧠"</span>
                        <span>"查看证据图谱"</span>
                    </A>

                    // 算力自检按钮
                    <button 
                        on:click=on_probe
                        disabled=probing
                        style="display: inline-flex; align-items: center; gap: 8px; padding: 8px 16px; background: #fff; color: #67c23a; border: 1px solid #67c23a; border-radius: 6px; font-size: 13px; font-weight: 600; cursor: pointer; transition: all 0.2s;"
                        class=move || if probing.get() { "btn-loading" } else { "" }
                    >
                        <span>{move || if probing.get() { "⌛" } else { "💊" }}</span>
                        <span>{move || if probing.get() { "体检中..." } else { "算力自检" }}</span>
                    </button>

                    <div style="display: flex; align-items: center; gap: 8px;">
                        <span class="typing-dot" style="background: #67c23a; width: 6px; height: 6px; box-shadow: 0 0 8px #67c23a;"></span>
                        <span style="font-size: 12px; color: #67c23a; font-weight: 600;">"LIVE"</span>
                    </div>
                </div>
            </header>

            // 第一行：总览卡片
            <DashboardKpiCards metrics_res=metrics_res />

            // 第二行：明细表格 + 轨迹面板
            <div style="display: grid; grid-template-columns: 2fr 1fr; gap: 24px;">
                <ModelMetricsTable metrics_res=metrics_res />
                <ReasoningTracePanel trace_res=trace_res />
            </div>
        </div>
    }
}
