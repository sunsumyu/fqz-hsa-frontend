use leptos::*;
use leptos_router::A;

#[component]
pub fn DashboardPage() -> impl IntoView {
    let (refresh_trigger, set_refresh_trigger) = create_signal(0);
    
    // 搜索、过滤和排序的状态信号
    let (search_query, set_search_query) = create_signal("".to_string());
    let (provider_filter, set_provider_filter) = create_signal("all".to_string());
    let (sort_field, set_sort_field) = create_signal("name".to_string());
    let (sort_desc, set_sort_desc) = create_signal(false);


    // 实时拉取后端指标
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

    // [V5.3.0] 算力体检 Action
    let (probing, set_probing) = create_signal(false);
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
                    // [V4.9.6] Memory Timeline 跳转按钮
                    <A href="/memory-auditor" attr:style="display: inline-flex; align-items: center; gap: 8px; padding: 8px 16px; background: white; color: #606266; border: 1px solid #dcdfe6; border-radius: 6px; font-size: 13px; font-weight: 600; text-decoration: none; box-shadow: 0 1px 4px rgba(0,0,0,0.05); transition: all 0.2s;">
                        <span>"⏳"</span>
                        <span>"记忆时间轴"</span>
                    </A>
                    // MemPalace 跳转按钮
                    <A href="/palace" attr:style="display: inline-flex; align-items: center; gap: 8px; padding: 8px 16px; background: linear-gradient(135deg, #0ea5e9, #3b82f6); color: white; border-radius: 6px; font-size: 13px; font-weight: 600; text-decoration: none; box-shadow: 0 2px 8px rgba(14,165,233,0.4);">
                        <span>"🧠"</span>
                        <span>"查看证据图谱"</span>
                    </A>

                    // [V5.3.0] 算力自检按钮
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

            // ---- 第一行：总览卡片（含今日调用次数 RPD）----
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

            <div style="display: grid; grid-template-columns: 2fr 1fr; gap: 24px;">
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

                    // 自定义样式以支持 hover 态与 focus 态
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
                                // 1. 关键字搜索与供应商过滤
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
                                
                                // 2. 根据选定字段与方向进行排序
                                let s_field = sort_field.get();
                                let s_desc = sort_desc.get();
                                filtered_models.sort_by(|a, b| {
                                    let ord = match s_field.as_str() {
                                        "name" => a.name.cmp(&b.name),
                                        "provider" => a.provider.cmp(&b.provider),
                                        "daily_used" => a.daily_used.cmp(&b.daily_used),
                                        "daily_quota" => a.daily_quota.cmp(&b.daily_quota),
                                        "remaining_tokens" => {
                                            let a_val = a.remaining_tokens.unwrap_or(0);
                                            let b_val = b.remaining_tokens.unwrap_or(0);
                                            a_val.cmp(&b_val)
                                        },
                                        "usage_pct" => a.usage_pct.partial_cmp(&b.usage_pct).unwrap_or(std::cmp::Ordering::Equal),
                                        "daily_requests" => a.daily_requests.cmp(&b.daily_requests),
                                        "current_rpm" => a.current_rpm.cmp(&b.current_rpm),
                                        "estimated_cost" => a.estimated_cost.partial_cmp(&b.estimated_cost).unwrap_or(std::cmp::Ordering::Equal),
                                        _ => a.name.cmp(&b.name),
                                    };
                                    if s_desc {
                                        ord.reverse()
                                    } else {
                                        ord
                                    }
                                });

                                // 辅助渲染排序指示符
                                let sort_indicator = move |field: &str| {
                                    if sort_field.get() == field {
                                        if sort_desc.get() { " ▼" } else { " ▲" }
                                    } else {
                                        ""
                                    }
                                };

                                view! {
                                    <table class="data-table">
                                        <thead>
                                            <tr>
                                                <th 
                                                    on:click=move |_| {
                                                        if sort_field.get() == "name" {
                                                            set_sort_desc.update(|d| *d = !*d);
                                                        } else {
                                                            set_sort_field.set("name".to_string());
                                                            set_sort_desc.set(false);
                                                        }
                                                    }
                                                    style="cursor: pointer; user-select: none;"
                                                >
                                                    "模型" {move || sort_indicator("name")}
                                                </th>
                                                <th 
                                                    on:click=move |_| {
                                                        if sort_field.get() == "provider" {
                                                            set_sort_desc.update(|d| *d = !*d);
                                                        } else {
                                                            set_sort_field.set("provider".to_string());
                                                            set_sort_desc.set(false);
                                                        }
                                                    }
                                                    style="cursor: pointer; user-select: none;"
                                                >
                                                    "供应商" {move || sort_indicator("provider")}
                                                </th>
                                                <th 
                                                    on:click=move |_| {
                                                        if sort_field.get() == "daily_used" {
                                                            set_sort_desc.update(|d| *d = !*d);
                                                        } else {
                                                            set_sort_field.set("daily_used".to_string());
                                                            set_sort_desc.set(false);
                                                        }
                                                    }
                                                    style="cursor: pointer; user-select: none;"
                                                >
                                                    "今日用量" {move || sort_indicator("daily_used")}
                                                </th>
                                                <th 
                                                    on:click=move |_| {
                                                        if sort_field.get() == "daily_quota" {
                                                            set_sort_desc.update(|d| *d = !*d);
                                                        } else {
                                                            set_sort_field.set("daily_quota".to_string());
                                                            set_sort_desc.set(false);
                                                        }
                                                    }
                                                    style="cursor: pointer; user-select: none;"
                                                >
                                                    "本地配额" {move || sort_indicator("daily_quota")}
                                                </th>
                                                <th 
                                                    on:click=move |_| {
                                                        if sort_field.get() == "remaining_tokens" {
                                                            set_sort_desc.update(|d| *d = !*d);
                                                        } else {
                                                            set_sort_field.set("remaining_tokens".to_string());
                                                            set_sort_desc.set(false);
                                                        }
                                                    }
                                                    style="cursor: pointer; user-select: none;"
                                                >
                                                    "云端余额" {move || sort_indicator("remaining_tokens")}
                                                </th>
                                                <th 
                                                    on:click=move |_| {
                                                        if sort_field.get() == "usage_pct" {
                                                            set_sort_desc.update(|d| *d = !*d);
                                                        } else {
                                                            set_sort_field.set("usage_pct".to_string());
                                                            set_sort_desc.set(false);
                                                        }
                                                    }
                                                    style="cursor: pointer; user-select: none;"
                                                >
                                                    "使用率" {move || sort_indicator("usage_pct")}
                                                </th>
                                                <th 
                                                    on:click=move |_| {
                                                        if sort_field.get() == "daily_requests" {
                                                            set_sort_desc.update(|d| *d = !*d);
                                                        } else {
                                                            set_sort_field.set("daily_requests".to_string());
                                                            set_sort_desc.set(false);
                                                        }
                                                    }
                                                    style="cursor: pointer; user-select: none;"
                                                >
                                                    "调用(RPD)" {move || sort_indicator("daily_requests")}
                                                </th>
                                                <th 
                                                    on:click=move |_| {
                                                        if sort_field.get() == "current_rpm" {
                                                            set_sort_desc.update(|d| *d = !*d);
                                                        } else {
                                                            set_sort_field.set("current_rpm".to_string());
                                                            set_sort_desc.set(false);
                                                        }
                                                    }
                                                    style="cursor: pointer; user-select: none;"
                                                >
                                                    "RPM" {move || sort_indicator("current_rpm")}
                                                </th>
                                                <th 
                                                    on:click=move |_| {
                                                        if sort_field.get() == "estimated_cost" {
                                                            set_sort_desc.update(|d| *d = !*d);
                                                        } else {
                                                            set_sort_field.set("estimated_cost".to_string());
                                                            set_sort_desc.set(false);
                                                        }
                                                    }
                                                    style="cursor: pointer; user-select: none;"
                                                >
                                                    "预估成本" {move || sort_indicator("estimated_cost")}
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
                                                    None => "-".to_string()
                                                };
                                                let provider_display = match mdl.provider.as_str() {
                                                    "volcengine" => "火山引擎".to_string(),
                                                    "dashscope" => "阿里百炼".to_string(),
                                                    "openai" => "OpenAI".to_string(),
                                                    other => other.to_string()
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
                                                        // 今日调用 RPD
                                                        <td><span style={format!("font-size: 12px; font-weight: 600; color: {};", rpd_color)}>{format!("{}/{}", mdl.daily_requests, mdl.rpd_limit)}</span></td>
                                                        // 当前 RPM 指示灯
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


                // ---- 右侧：推演轨迹面板 ----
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
            </div>
        </div>
    }
}

fn format_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.2}M t", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k t", n as f64 / 1_000.0)
    } else {
        format!("{} t", n)
    }
}
