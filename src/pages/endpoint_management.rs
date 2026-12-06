use leptos::*;
use leptos_router::A;
use crate::api::client::{get_usage_stats, reset_blacklists};
use crate::utils::format::format_tokens;

#[component]
pub fn EndpointManagementPage() -> impl IntoView {
    let (refresh_trigger, set_refresh_trigger) = create_signal(0);
    let (current_filter, set_current_filter) = create_signal("all".to_string());
    let (search_query, set_search_query) = create_signal("".to_string());
    let (probing, set_probing) = create_signal(false);

    // Dynamic data resource
    let stats_res = create_resource(
        move || refresh_trigger.get(),
        |_| async { get_usage_stats().await }
    );

    // Auto-polling interval: 15s
    let poll_interval = set_interval_with_handle(
        move || {
            set_refresh_trigger.update(|n| *n += 1);
        },
        std::time::Duration::from_secs(15),
    );

    on_cleanup(move || {
        if let Ok(handle) = poll_interval {
            handle.clear();
        }
    });

    // Probing action handler
    let on_probe = move |_| {
        set_probing.set(true);
        spawn_local(async move {
            let _ = reset_blacklists().await;
            set_probing.set(false);
            set_refresh_trigger.update(|n| *n += 1);
        });
    };

    // Force reload handler
    let on_force_reload = move |_| {
        set_refresh_trigger.update(|n| *n += 1);
    };



    view! {
        <div class="endpoint-mgmt-container">
            <style>
                r#"
                .endpoint-mgmt-container {
                    background: radial-gradient(circle at 50% 0%, #0f172a 0%, #020617 80%);
                    color: #f8fafc;
                    min-height: 100vh;
                    padding: 40px;
                    font-family: 'Outfit', sans-serif;
                }
                .top-nav {
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                    margin-bottom: 20px;
                }
                .back-link {
                    color: #64748b;
                    text-decoration: none;
                    font-size: 0.9rem;
                    display: inline-flex;
                    align-items: center;
                    gap: 6px;
                    transition: all 0.2s ease;
                    font-weight: 500;
                }
                .back-link:hover {
                    color: #38bdf8;
                    transform: translateX(-4px);
                }
                .status-banner {
                    display: flex;
                    align-items: center;
                    gap: 10px;
                    padding: 10px 18px;
                    border-radius: 8px;
                    font-size: 0.85rem;
                    font-weight: 500;
                    margin-bottom: 30px;
                    border: 1px solid transparent;
                }
                .status-banner.live {
                    background: rgba(16, 185, 129, 0.08);
                    border-color: rgba(16, 185, 129, 0.2);
                    color: #10b981;
                }
                .status-banner.sandbox {
                    background: rgba(251, 191, 36, 0.08);
                    border-color: rgba(251, 191, 36, 0.2);
                    color: #fbbf24;
                }
                .status-dot-pulse {
                    width: 8px;
                    height: 8px;
                    border-radius: 50%;
                    display: inline-block;
                }
                .live .status-dot-pulse {
                    background-color: #10b981;
                    box-shadow: 0 0 0 0 rgba(16, 185, 129, 0.7);
                    animation: pulse-success 2s infinite;
                }
                .sandbox .status-dot-pulse {
                    background-color: #fbbf24;
                    box-shadow: 0 0 0 0 rgba(251, 191, 36, 0.7);
                    animation: pulse-warning 2s infinite;
                }
                @keyframes pulse-success {
                    0% { transform: scale(0.95); box-shadow: 0 0 0 0 rgba(16, 185, 129, 0.7); }
                    70% { transform: scale(1); box-shadow: 0 0 0 6px rgba(16, 185, 129, 0); }
                    100% { transform: scale(0.95); box-shadow: 0 0 0 0 rgba(16, 185, 129, 0); }
                }
                @keyframes pulse-warning {
                    0% { transform: scale(0.95); box-shadow: 0 0 0 0 rgba(251, 191, 36, 0.7); }
                    70% { transform: scale(1); box-shadow: 0 0 0 6px rgba(251, 191, 36, 0); }
                    100% { transform: scale(0.95); box-shadow: 0 0 0 0 rgba(251, 191, 36, 0); }
                }
                .header {
                    display: flex;
                    justify-content: space-between;
                    align-items: flex-start;
                    margin-bottom: 35px;
                }
                .header-title h1 {
                    font-size: 2.2rem;
                    font-weight: 800;
                    margin: 0;
                    letter-spacing: -0.02em;
                    background: linear-gradient(135deg, #f8fafc 30%, #94a3b8 100%);
                    -webkit-background-clip: text;
                    -webkit-text-fill-color: transparent;
                    margin-bottom: 6px;
                }
                .header-title p {
                    color: #64748b;
                    font-size: 1rem;
                    margin: 0;
                }
                .global-actions {
                    display: flex;
                    gap: 12px;
                }
                .ep-btn {
                    background: rgba(30, 41, 59, 0.5);
                    border: 1px solid rgba(255, 255, 255, 0.08);
                    color: #f8fafc;
                    padding: 10px 20px;
                    border-radius: 10px;
                    cursor: pointer;
                    font-family: inherit;
                    font-size: 0.9rem;
                    font-weight: 600;
                    display: inline-flex;
                    align-items: center;
                    gap: 8px;
                    transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
                }
                .ep-btn:hover {
                    background: #1e293b;
                    border-color: #38bdf8;
                    box-shadow: 0 0 15px rgba(56, 189, 248, 0.15);
                }
                .ep-btn:disabled {
                    opacity: 0.6;
                    cursor: not-allowed;
                }
                .ep-btn-primary {
                    background: #38bdf8;
                    color: #020617;
                    border-color: #38bdf8;
                }
                .ep-btn-primary:hover {
                    background: #7dd3fc;
                    box-shadow: 0 0 20px rgba(56, 189, 248, 0.4);
                }
                .kpi-grid {
                    display: grid;
                    grid-template-columns: repeat(4, 1fr);
                    gap: 20px;
                    margin-bottom: 35px;
                }
                .kpi-card {
                    background: rgba(15, 23, 42, 0.6);
                    backdrop-filter: blur(12px);
                    border: 1px solid rgba(255, 255, 255, 0.08);
                    border-radius: 16px;
                    padding: 22px 24px;
                    transition: transform 0.3s ease, border-color 0.3s ease;
                }
                .kpi-card:hover {
                    border-color: rgba(255, 255, 255, 0.15);
                    transform: translateY(-2px);
                }
                .kpi-label {
                    font-size: 0.75rem;
                    color: #64748b;
                    text-transform: uppercase;
                    letter-spacing: 0.08em;
                    margin-bottom: 12px;
                    font-weight: 600;
                }
                .kpi-value {
                    font-size: 2.2rem;
                    font-weight: 800;
                    line-height: 1;
                    margin-bottom: 8px;
                }
                .kpi-trend {
                    font-size: 0.8rem;
                    color: #64748b;
                }
                .filter-bar {
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                    background: rgba(15, 23, 42, 0.4);
                    border: 1px solid rgba(255, 255, 255, 0.08);
                    padding: 12px 20px;
                    border-radius: 12px;
                    margin-bottom: 30px;
                    gap: 20px;
                }
                .filter-tabs {
                    display: flex;
                    gap: 6px;
                }
                .filter-tab {
                    background: transparent;
                    border: none;
                    color: #64748b;
                    padding: 6px 14px;
                    border-radius: 8px;
                    cursor: pointer;
                    font-family: inherit;
                    font-size: 0.85rem;
                    font-weight: 500;
                    transition: all 0.2s ease;
                }
                .filter-tab:hover {
                    color: #f8fafc;
                }
                .filter-tab.active {
                    background: rgba(56, 189, 248, 0.15);
                    color: #38bdf8;
                    font-weight: 600;
                }
                .search-box {
                    position: relative;
                    flex: 1;
                    max-width: 350px;
                }
                .search-input {
                    width: 100%;
                    background: rgba(30, 41, 59, 0.4);
                    border: 1px solid rgba(255, 255, 255, 0.08);
                    color: #f8fafc;
                    padding: 8px 16px 8px 36px;
                    border-radius: 8px;
                    font-family: inherit;
                    font-size: 0.85rem;
                    outline: none;
                    transition: all 0.2s ease;
                }
                .search-input:focus {
                    border-color: #38bdf8;
                    background: rgba(30, 41, 59, 0.7);
                }
                .search-icon {
                    position: absolute;
                    left: 12px;
                    top: 50%;
                    transform: translateY(-50%);
                    color: #64748b;
                    font-size: 0.9rem;
                    pointer-events: none;
                }
                .grid {
                    display: grid;
                    grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));
                    gap: 24px;
                }
                .node-card {
                    background: rgba(15, 23, 42, 0.6);
                    backdrop-filter: blur(16px);
                    border: 1px solid rgba(255, 255, 255, 0.08);
                    border-radius: 18px;
                    padding: 24px;
                    position: relative;
                    overflow: hidden;
                    display: flex;
                    flex-direction: column;
                    box-shadow: 0 4px 30px rgba(0, 0, 0, 0.15);
                    transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
                }
                .node-card:hover {
                    transform: translateY(-6px);
                    border-color: rgba(56, 189, 248, 0.3);
                    box-shadow: 0 10px 30px -10px rgba(56, 189, 248, 0.2);
                }
                .platform-tag {
                    position: absolute;
                    top: 0;
                    right: 0;
                    padding: 5px 16px;
                    font-size: 0.7rem;
                    font-weight: 800;
                    text-transform: uppercase;
                    border-bottom-left-radius: 12px;
                    letter-spacing: 0.05em;
                }
                .tag-volcengine { background: linear-gradient(135deg, #ff4d4f, #ff7875); color: white; }
                .tag-bailian { background: linear-gradient(135deg, #10b981, #52c41a); color: white; }
                .tag-deepseek { background: linear-gradient(135deg, #818cf8, #a4b5ff); color: white; }
                .node-id {
                    font-size: 1.3rem;
                    font-weight: 800;
                    margin-bottom: 4px;
                    color: #f8fafc;
                    max-width: 75%;
                    overflow: hidden;
                    text-overflow: ellipsis;
                    white-space: nowrap;
                }
                .model-name {
                    color: #64748b;
                    font-family: monospace;
                    font-size: 0.8rem;
                    margin-bottom: 20px;
                    overflow: hidden;
                    text-overflow: ellipsis;
                    white-space: nowrap;
                }
                .stat-row {
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                    margin-bottom: 12px;
                    font-size: 0.9rem;
                }
                .stat-label {
                    color: #64748b;
                    font-weight: 500;
                }
                .stat-value {
                    font-weight: 600;
                    color: #f8fafc;
                }
                .status-pill {
                    padding: 3px 10px;
                    border-radius: 6px;
                    font-size: 0.75rem;
                    font-weight: 700;
                    display: inline-flex;
                    align-items: center;
                    gap: 5px;
                }
                .status-pill.ACTIVE {
                    background: rgba(16, 185, 129, 0.15);
                    color: #10b981;
                }
                .status-pill.STANDBY {
                    background: rgba(100, 116, 139, 0.15);
                    color: #64748b;
                }
                .status-pill.BLACKLISTED {
                    background: rgba(239, 68, 68, 0.15);
                    color: #ef4444;
                    animation: pulse-red-pill 2s infinite;
                }
                @keyframes pulse-red-pill {
                    0% { box-shadow: 0 0 0 0 rgba(239, 68, 68, 0.4); }
                    70% { box-shadow: 0 0 0 6px rgba(239, 68, 68, 0); }
                    100% { box-shadow: 0 0 0 0 rgba(239, 68, 68, 0); }
                }
                .progress-box {
                    margin-top: 15px;
                    margin-bottom: 15px;
                }
                .progress-header {
                    display: flex;
                    justify-content: space-between;
                    font-size: 0.75rem;
                    color: #64748b;
                    margin-bottom: 6px;
                    font-weight: 500;
                }
                .progress-container {
                    height: 6px;
                    background: #1e293b;
                    border-radius: 3px;
                    overflow: hidden;
                }
                .progress-bar {
                    height: 100%;
                    background: linear-gradient(90deg, #38bdf8, #818cf8);
                    border-radius: 3px;
                    transition: width 0.6s cubic-bezier(0.4, 0, 0.2, 1);
                }
                .prediction-box {
                    margin-top: auto;
                    background: rgba(56, 189, 248, 0.04);
                    padding: 14px 16px;
                    border-radius: 10px;
                    border: 1px dashed rgba(56, 189, 248, 0.2);
                    transition: all 0.3s ease;
                }
                .node-card:hover .prediction-box {
                    background: rgba(56, 189, 248, 0.08);
                    border-color: rgba(56, 189, 248, 0.4);
                }
                .prediction-header {
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                }
                .prediction-label {
                    font-size: 0.8rem;
                    color: #64748b;
                    font-weight: 500;
                }
                .prediction-value {
                    font-size: 1.15rem;
                    font-weight: 800;
                }
                .prediction-sub {
                    font-size: 0.65rem;
                    color: #64748b;
                    margin-top: 6px;
                    line-height: 1.3;
                }
                .error-hint {
                    margin-top: 10px;
                    font-size: 0.72rem;
                    color: #ef4444;
                    background: rgba(239, 68, 68, 0.08);
                    padding: 8px 12px;
                    border-radius: 6px;
                    border-left: 3px solid #ef4444;
                    font-family: monospace;
                    word-break: break-all;
                }
                .empty-state {
                    grid-column: 1 / -1;
                    text-align: center;
                    padding: 80px 40px;
                    background: rgba(15, 23, 42, 0.6);
                    border: 1px dashed rgba(255, 255, 255, 0.08);
                    border-radius: 18px;
                    color: #64748b;
                }
                .empty-state-icon {
                    font-size: 3rem;
                    margin-bottom: 15px;
                }
                .empty-state h3 {
                    color: #f8fafc;
                    margin-bottom: 8px;
                    font-size: 1.2rem;
                }
                "#
            </style>

            <div class="top-nav">
                <A href="/portal" class="back-link">"← 返回指挥中枢"</A>
                <div class="status-banner live">
                    <span class="status-dot-pulse"></span>
                    <span>"物理链路实时并网中 (最后同步: " {move || format_time_now()} ")"</span>
                </div>
            </div>

            <div class="header">
                <div class="header-title">
                    <h1>"算力基础设施监控"</h1>
                    <p>"实时追踪物理节点健康度与并发调度瓶颈"</p>
                </div>
                <div class="global-actions">
                    <button 
                        class="ep-btn" 
                        on:click=on_probe
                        disabled=probing
                    >
                        <span>{move || if probing.get() { "🔄 物理体检拨测中..." } else { "⚡ 触发全网体检" }}</span>
                    </button>
                    <button class="ep-btn ep-btn-primary" on:click=on_force_reload>"🔄 强制刷新"</button>
                </div>
            </div>

            <Transition fallback=move || view! { <div style="color:#64748b;">"正在连接物理并网集群..."</div> }>
                {move || {
                    let mut nodes = stats_res.get().and_then(|res| res.ok().and_then(|resp| resp.ok.then(|| resp.data.nodes))).unwrap_or_default();
                    let total_nodes = nodes.len();
                    let total_tokens: u64 = nodes.iter().map(|n| n.daily_tokens).sum();
                    let active_nodes = nodes.iter().filter(|n| n.status == "ACTIVE").count();
                    let blacklisted_nodes = nodes.iter().filter(|n| n.status == "BLACKLISTED").count();
                    let total_cost: f64 = nodes.iter().map(|n| n.cost_usd).sum();

                    // Apply current filters
                    let filter = current_filter.get();
                    if filter == "ppio" {
                        nodes.retain(|n| n.id.to_lowercase().contains("ppio") || n.provider.eq_ignore_ascii_case("ppio"));
                    } else if filter == "volcengine" {
                        nodes.retain(|n| n.id.to_lowercase().contains("volc") || n.id.to_lowercase().contains("doubao") || n.provider == "火山引擎");
                    } else if filter == "bailian" {
                        nodes.retain(|n| n.id.to_lowercase().contains("bailian") || n.id.to_lowercase().contains("qwen") || n.id.to_lowercase().contains("deepseek") || n.provider == "阿里云百炼" || n.provider == "DeepSeek" || n.provider == "dashscope");
                    } else if filter == "blacklisted" {
                        nodes.retain(|n| n.status == "BLACKLISTED");
                    }

                    // Apply search query
                    let query = search_query.get().trim().to_lowercase();
                    if !query.is_empty() {
                        nodes.retain(|n| n.id.to_lowercase().contains(&query) || n.provider.to_lowercase().contains(&query));
                    }

                    view! {
                        <div>
                            
                            <div class="kpi-grid">
                                <div class="kpi-card">
                                    <div class="kpi-label">"物理节点总数"</div>
                                    <div class="kpi-value">{total_nodes}</div>
                                    <div class="kpi-trend">"已注册算力端点"</div>
                                </div>
                                <div class="kpi-card">
                                    <div class="kpi-label">"今日总消耗"</div>
                                    <div class="kpi-value" style="color: #38bdf8;">{format_tokens(total_tokens)}</div>
                                    <div class="kpi-trend">"Tokens (全链路)"</div>
                                </div>
                                <div class="kpi-card">
                                    <div class="kpi-label">"当前运行状况"</div>
                                    <div class="kpi-value" style="color: #10b981;">{format!("{}/{}", active_nodes, total_nodes)}</div>
                                    <div class="kpi-trend" style="color: #ef4444;">{blacklisted_nodes} " 个熔断冷却中"</div>
                                </div>
                                <div class="kpi-card">
                                    <div class="kpi-label">"今日预计费用"</div>
                                    <div class="kpi-value" style="color: #fbbf24;">{format!("${:.3}", total_cost)}</div>
                                    <div class="kpi-trend">"USD (本地配额估算)"</div>
                                </div>
                            </div>

                            
                            <div class="filter-bar">
                                <div class="filter-tabs">
                                    <button class=move || if current_filter.get() == "all" { "filter-tab active" } else { "filter-tab" } on:click=move |_| set_current_filter.set("all".to_string())>"全部端点"</button>
                                    <button class=move || if current_filter.get() == "ppio" { "filter-tab active" } else { "filter-tab" } on:click=move |_| set_current_filter.set("ppio".to_string())>"PPIO"</button>
                                    <button class=move || if current_filter.get() == "volcengine" { "filter-tab active" } else { "filter-tab" } on:click=move |_| set_current_filter.set("volcengine".to_string())>"火山引擎"</button>
                                    <button class=move || if current_filter.get() == "bailian" { "filter-tab active" } else { "filter-tab" } on:click=move |_| set_current_filter.set("bailian".to_string())>"阿里云百炼"</button>
                                    <button class=move || if current_filter.get() == "blacklisted" { "filter-tab active" } else { "filter-tab" } on:click=move |_| set_current_filter.set("blacklisted".to_string())>"异常熔断"</button>
                                </div>
                                <div class="search-box">
                                    <span class="search-icon">"🔍"</span>
                                    <input 
                                        type="text" 
                                        class="search-input" 
                                        placeholder="输入节点 ID 或模型名称进行搜索..."
                                        prop:value=search_query
                                        on:input=move |ev| set_search_query.set(event_target_value(&ev))
                                    />
                                </div>
                            </div>

                            
                            <div class="grid">
                                {if nodes.is_empty() {
                                    view! {
                                        <div class="empty-state">
                                            <div class="empty-state-icon">"🛸"</div>
                                            <h3>"未找到任何端点"</h3>
                                            <p style="color: #64748b; font-size: 0.9rem;">"请尝试调整您的过滤标签或搜索关键词。"</p>
                                        </div>
                                    }.into_view()
                                } else {
                                    nodes.into_iter().map(|node| {
                                        let id_lower = node.id.to_lowercase();
                                        let is_ppio = id_lower.contains("ppio") || node.provider.eq_ignore_ascii_case("ppio");
                                        let is_volc = id_lower.contains("volc") || id_lower.contains("doubao") || node.provider == "火山引擎";
                                        let is_bailian = id_lower.contains("qwen") || id_lower.contains("bailian") || id_lower.contains("dashscope") || node.provider == "阿里云百炼";
                                        let is_ds = id_lower.contains("deepseek") || node.provider == "DeepSeek";

                                        let platform_class = if is_ppio {
                                            "platform-tag tag-deepseek"
                                        } else if is_volc {
                                            "platform-tag tag-volcengine"
                                        } else if is_ds {
                                            "platform-tag tag-deepseek"
                                        } else {
                                            "platform-tag tag-bailian"
                                        };
                                        let platform_label = if is_ppio {
                                            "PPIO"
                                        } else if is_volc {
                                            "火山引擎"
                                        } else if is_bailian {
                                            "阿里云百炼"
                                        } else if is_ds {
                                            "DeepSeek"
                                        } else {
                                            "其他平台"
                                        };

                                        let status_class = format!("status-pill {}", node.status);
                                        let status_label = match node.status.as_str() {
                                            "ACTIVE" => "活跃正常",
                                            "STANDBY" => "热备待机",
                                            "BLACKLISTED" => "熔断封禁",
                                            _ => "未知状态"
                                        };

                                        // Render burnout prediction
                                        let burnout_val = match &node.burnout_rounds {
                                            serde_json::Value::Number(num) => format!("{} 轮测试", num),
                                            serde_json::Value::String(s) => if s == "∞" { "无上限".to_string() } else { format!("{} 轮测试", s) },
                                            _ => "无上限".to_string()
                                        };
                                        let rounds_color = if node.status == "BLACKLISTED" || burnout_val.contains("0") {
                                            "#ef4444"
                                        } else if burnout_val.contains("轮") && burnout_val.split_whitespace().next().and_then(|x| x.parse::<i32>().ok()).unwrap_or(999) < 30 {
                                            "#fbbf24"
                                        } else {
                                            "#10b981"
                                        };

                                        view! {
                                            <div class="node-card">
                                                <div class=platform_class>{platform_label}</div>
                                                <div class="node-id" title=node.id.clone()>{node.id.clone()}</div>
                                                <div class="model-name" title=node.id.clone()>{node.provider.clone()}</div>

                                                <div class="stat-row">
                                                    <span class="stat-label">"调度通道"</span>
                                                    <span class="stat-value" style="color: #38bdf8;">{node.id.clone()}</span>
                                                </div>
                                                <div class="stat-row">
                                                    <span class="stat-label">"物理健康状况"</span>
                                                    <span class=status_class>{status_label}</span>
                                                </div>
                                                <div class="stat-row">
                                                    <span class="stat-label">"调度权重"</span>
                                                    <span class="stat-value">{
                                                        let w = node.weight.unwrap_or(if node.tier == 1 { 100 } else { 30 });
                                                        if node.tier == 1 { format!("核心 ({})", w) } else { format!("备份 ({})", w) }
                                                    }</span>
                                                </div>
                                                <div class="stat-row">
                                                    <span class="stat-label">"物理节点耗时"</span>
                                                    <span class="stat-value" style="font-family: monospace;">{node.avg_latency_ms} " ms"</span>
                                                </div>

                                                <div class="progress-box">
                                                    <div class="progress-header">
                                                        <span>"今日配额消耗"</span>
                                                        <span>{format!("{:.1}% (Quota: {})", node.quota_pct, format_tokens(node.daily_quota))}</span>
                                                    </div>
                                                    <div class="progress-container">
                                                        <div 
                                                            class="progress-bar" 
                                                            style=format!("width: {}%; background: {};", node.quota_pct.min(100.0), if node.quota_pct > 80.0 { "#ef4444" } else { "linear-gradient(90deg, #38bdf8, #818cf8)" })
                                                        ></div>
                                                    </div>
                                                </div>

                                                <div class="prediction-box">
                                                    <div class="prediction-header">
                                                        <span class="prediction-label">"预测可承载"</span>
                                                        <span class="prediction-value" style=format!("color: {}", rounds_color)>{burnout_val}</span>
                                                    </div>
                                                    <div class="prediction-sub">
                                                        "按标准医保审计任务平均消耗 4.5k Tokens 估算剩余可用轮次。"
                                                    </div>
                                                </div>

                                                {node.last_error.map(|err| view! {
                                                    <div class="error-hint" title=err.clone()>
                                                        <strong>"⚠️ 崩溃报告:"</strong> {if err.len() > 80 { format!("{}...", &err[..80]) } else { err }}
                                                    </div>
                                                })}
                                            </div>
                                        }
                                    }).collect_view()
                                }}
                            </div>
                        </div>
                    }
                }}
            </Transition>
        </div>
    }
}

fn format_time_now() -> String {
    js_sys::Date::new_0().to_locale_time_string("zh-CN").into()
}
