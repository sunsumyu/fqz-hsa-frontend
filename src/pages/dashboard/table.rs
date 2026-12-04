//! Model metrics table with search, provider filter, and column sorting

use leptos::*;
use crate::api::client::MetricsResponse;
use crate::utils::format::format_tokens;
use super::sorter::{ModelTableSorter, SortColumn};

#[component]
pub fn ModelMetricsTable(
    metrics_res: Resource<usize, Result<MetricsResponse, String>>,
) -> impl IntoView {
    let (search_query, set_search_query) = create_signal(String::new());
    let (provider_filter, set_provider_filter) = create_signal("all".to_string());
    let (sorter, set_sorter) = create_signal(ModelTableSorter::new());

    let toggle_sort = move |col: SortColumn| {
        set_sorter.update(|s| s.toggle(col));
    };

    let sort_indicator = move |col: SortColumn| {
        sorter.with(|s| s.indicator(col))
    };

    view! {
        <div class="card" style="padding: 0; box-shadow: 0 4px 12px rgba(0, 0, 0, 0.05); border-radius: 8px; overflow: hidden; background: #fff;">
            <div style="padding: 16px 24px; border-bottom: 1px solid #f0f0f0; font-weight: 600; font-size: 15px; display: flex; justify-content: space-between; align-items: center; background: #fff;">
                <span style="color: #1a1a1a; font-size: 16px;">"模型算力消耗明细"</span>
                <span style="font-size: 11px; color: #909399;">"每 8 秒自动刷新"</span>
            </div>
            
            // 搜索与过滤工具栏
            <div style="padding: 12px 24px; display: flex; flex-wrap: wrap; gap: 16px; align-items: center; justify-content: space-between; border-bottom: 1px solid #f0f0f0; background: #fafafa;">
                <div style="position: relative; flex: 1; min-width: 260px; max-width: 360px;">
                    <span style="position: absolute; left: 12px; top: 50%; transform: translateY(-50%); color: #909399; font-size: 14px;">"🔍"</span>
                    <input 
                        type="text" 
                        placeholder="搜索模型名称或ID..." 
                        prop:value=search_query
                        on:input=move |ev| {
                            set_search_query.set(event_target_value(&ev));
                        }
                        style="width: 100%; padding: 8px 12px 8px 36px; border: 1px solid #dcdfe6; border-radius: 6px; font-size: 13px; outline: none; transition: all 0.2s; background: #fff; box-shadow: inset 0 1px 2px rgba(0,0,0,0.05);"
                        class="search-input"
                    />
                </div>
                
                <div style="display: flex; gap: 6px; align-items: center; flex-wrap: wrap;">
                    <span style="font-size: 12px; color: #909399; font-weight: 600; margin-right: 4px;">"供应商过滤:"</span>
                    {
                        vec![
                            ("all", "全部"),
                            ("volcengine", "火山引擎"),
                            ("dashscope", "阿里百炼"),
                            ("openai", "OpenAI"),
                        ]
                        .into_iter()
                        .map(|(key, label)| {
                            let is_active = move || provider_filter.get() == key;
                            view! {
                                <button 
                                    on:click=move |_| {
                                        set_provider_filter.set(key.to_string());
                                    }
                                    style=move || {
                                        if is_active() {
                                            "padding: 6px 14px; font-size: 12px; font-weight: 600; border-radius: 6px; border: 1px solid #1890ff; background: #e6f7ff; color: #1890ff; cursor: pointer; transition: all 0.2s; box-shadow: 0 2px 4px rgba(24,144,255,0.1);"
                                        } else {
                                            "padding: 6px 14px; font-size: 12px; font-weight: 500; border-radius: 6px; border: 1px solid #dcdfe6; background: #fff; color: #606266; cursor: pointer; transition: all 0.2s;"
                                        }
                                    }
                                >
                                    {label}
                                </button>
                            }
                        })
                        .collect_view()
                    }
                </div>
            </div>

            <style>
                r#".search-input:focus {
                    border-color: #1890ff !important;
                    box-shadow: 0 0 0 2px rgba(24, 144, 255, 0.2) !important;
                    background-color: #fff;
                }
                .data-table th {
                    transition: all 0.2s ease;
                }
                .data-table th:hover {
                    background-color: #f5f5f5 !important;
                    color: #1890ff !important;
                }
                .search-input {
                    font-family: inherit;
                }"#
            </style>

            <Transition fallback=move || view! { <div style="padding: 24px; color: #909399;">"加载中..."</div> }>
                {move || metrics_res.get().map(|res| match res {
                    Ok(m) => {
                        let mut filtered_models = m.models.clone();
                        
                        let query = search_query.get().trim().to_lowercase();
                        if !query.is_empty() {
                            filtered_models.retain(|mdl| {
                                mdl.name.to_lowercase().contains(&query) || mdl.id.to_lowercase().contains(&query)
                            });
                        }
                        
                        let p_filter = provider_filter.get();
                        if p_filter != "all" {
                            filtered_models.retain(|mdl| mdl.provider == p_filter);
                        }
                        
                        // Sort models using encapsulated Strategy
                        sorter.with(|s| s.sort(&mut filtered_models));

                        view! {
                            <table class="data-table">
                                <thead>
                                    <tr>
                                        <th on:click=move |_| toggle_sort(SortColumn::Name) style="cursor: pointer; user-select: none;">
                                            "模型" {move || sort_indicator(SortColumn::Name)}
                                        </th>
                                        <th on:click=move |_| toggle_sort(SortColumn::Provider) style="cursor: pointer; user-select: none;">
                                            "供应商" {move || sort_indicator(SortColumn::Provider)}
                                        </th>
                                        <th on:click=move |_| toggle_sort(SortColumn::DailyUsed) style="cursor: pointer; user-select: none;">
                                            "今日用量" {move || sort_indicator(SortColumn::DailyUsed)}
                                        </th>
                                        <th on:click=move |_| toggle_sort(SortColumn::DailyQuota) style="cursor: pointer; user-select: none;">
                                            "本地配额" {move || sort_indicator(SortColumn::DailyQuota)}
                                        </th>
                                        <th on:click=move |_| toggle_sort(SortColumn::RemainingTokens) style="cursor: pointer; user-select: none;">
                                            "云端余额" {move || sort_indicator(SortColumn::RemainingTokens)}
                                        </th>
                                        <th on:click=move |_| toggle_sort(SortColumn::UsagePct) style="cursor: pointer; user-select: none;">
                                            "使用率" {move || sort_indicator(SortColumn::UsagePct)}
                                        </th>
                                        <th on:click=move |_| toggle_sort(SortColumn::DailyRequests) style="cursor: pointer; user-select: none;">
                                            "调用(RPD)" {move || sort_indicator(SortColumn::DailyRequests)}
                                        </th>
                                        <th on:click=move |_| toggle_sort(SortColumn::CurrentRpm) style="cursor: pointer; user-select: none;">
                                            "RPM" {move || sort_indicator(SortColumn::CurrentRpm)}
                                        </th>
                                        <th on:click=move |_| toggle_sort(SortColumn::EstimatedCost) style="cursor: pointer; user-select: none;">
                                            "预估成本" {move || sort_indicator(SortColumn::EstimatedCost)}
                                        </th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {filtered_models.into_iter().map(|mdl| {
                                        let pct = mdl.usage_pct;
                                        let bar_color = if pct > 80.0 { "#f5222d" } else if pct > 50.0 { "#faad14" } else { "#52c41a" };
                                        let rpm_pct = if mdl.rpm_limit > 0 { mdl.current_rpm as f64 / mdl.rpm_limit as f64 * 100.0 } else { 0.0 };
                                        let rpm_color = if rpm_pct > 80.0 { "#f5222d" } else if rpm_pct > 50.0 { "#faad14" } else { "#52c41a" };
                                        let rpd_pct = if mdl.rpd_limit > 0 { mdl.daily_requests as f64 / mdl.rpd_limit as f64 * 100.0 } else { 0.0 };
                                        let rpd_color = if rpd_pct > 80.0 { "#f5222d" } else { "#606266" };
                                        let remaining_display = match mdl.remaining_tokens {
                                            Some(t) => format_tokens(t),
                                            None => "-".to_string(),
                                        };
                                        let provider_display = match mdl.provider.as_str() {
                                            "volcengine" => "火山引擎".to_string(),
                                            "dashscope" => "阿里百炼".to_string(),
                                            "openai" => "OpenAI".to_string(),
                                            other => other.to_string(),
                                        };
                                        view! {
                                            <tr>
                                                <td style="font-weight: 600;">{mdl.name.clone()}</td>
                                                <td><span class="status-badge status-init">{provider_display}</span></td>
                                                <td>{format_tokens(mdl.daily_used)}</td>
                                                <td style="color: #909399;">{format_tokens(mdl.daily_quota)}</td>
                                                <td style="color: #1890ff; font-weight: 500;">{remaining_display}</td>
                                                <td>
                                                    <div style="display: flex; align-items: center; gap: 8px;">
                                                         <div style="flex: 1; height: 8px; background: #f0f0f0; border-radius: 4px; overflow: hidden;">
                                                            <div style={format!("width: {}%; height: 100%; background: {}; border-radius: 4px; transition: width 0.6s ease;", pct.min(100.0), bar_color)}></div>
                                                         </div>
                                                         <span style="font-size: 12px; font-weight: 600; min-width: 40px;">{format!("{:.1}%", pct)}</span>
                                                    </div>
                                                </td>
                                                <td><span style={format!("font-size: 12px; font-weight: 600; color: {};", rpd_color)}>{format!("{}/{}", mdl.daily_requests, mdl.rpd_limit)}</span></td>
                                                <td>
                                                     <div style="display: flex; align-items: center; gap: 6px;">
                                                         <div style={format!("width: 8px; height: 8px; border-radius: 50%; background: {}; box-shadow: 0 0 4px {};", rpm_color, rpm_color)}></div>
                                                         <span style="font-size: 12px;">{format!("{}/{}", mdl.current_rpm, mdl.rpm_limit)}</span>
                                                     </div>
                                                </td>
                                                <td style="color: #faad14; font-weight: 500;">{format!("¥{:.4}", mdl.estimated_cost)}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_view()
                    },
                    Err(_) => view! { <div style="padding: 24px; color: #f5222d;">"加载失败"</div> }.into_view()
                })}
            </Transition>
        </div>
    }
}
