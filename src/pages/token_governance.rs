use leptos::*;
use leptos_router::A;
use crate::api::client::{get_usage_stats, reset_blacklists};
use crate::utils::format::format_tokens;

#[component]
pub fn TokenGovernancePage() -> impl IntoView {
    let (refresh_trigger, set_refresh_trigger) = create_signal(0);
    let (probing, set_probing) = create_signal(false);

    // Fetch live usage stats
    let stats_res = create_resource(
        move || refresh_trigger.get(),
        |_| async { get_usage_stats().await }
    );

    // Polling interval: 20s
    let poll_interval = set_interval_with_handle(
        move || {
            set_refresh_trigger.update(|n| *n += 1);
        },
        std::time::Duration::from_secs(20),
    );

    on_cleanup(move || {
        if let Ok(handle) = poll_interval {
            handle.clear();
        }
    });

    let on_refresh = move |_| {
        set_refresh_trigger.update(|n| *n += 1);
    };

    let on_reset_blacklists = move |_| {
        if let Some(win) = web_sys::window() {
            if win.confirm_with_message("确认清除所有黑名单并恢复全部算力节点？").unwrap_or(false) {
                set_probing.set(true);
                spawn_local(async move {
                    let _ = reset_blacklists().await;
                    set_probing.set(false);
                    set_refresh_trigger.update(|n| *n += 1);
                });
            }
        }
    };



    view! {
        <div class="token-gov-container">
            <style>
                r#"
                .token-gov-container {
                    background: #020617;
                    color: #f8fafc;
                    min-height: 100vh;
                    padding: 40px;
                    font-family: 'Outfit', sans-serif;
                }
                .back-link {
                    color: #64748b;
                    text-decoration: none;
                    font-size: 0.9rem;
                    display: inline-flex;
                    align-items: center;
                    gap: 6px;
                    margin-bottom: 24px;
                    transition: 0.2s;
                }
                .back-link:hover { color: #10b981; }
                .header {
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                    margin-bottom: 32px;
                }
                .header h1 { font-size: 1.9rem; font-weight: 800; margin: 0; }
                .header h1 span {
                    background: linear-gradient(135deg, #10b981, #38bdf8);
                    -webkit-background-clip: text;
                    -webkit-text-fill-color: transparent;
                }
                .refresh-btn {
                    background: #1e293b;
                    border: 1px solid #334155;
                    color: #10b981;
                    padding: 10px 22px;
                    border-radius: 8px;
                    cursor: pointer;
                    font-family: 'Outfit', sans-serif;
                    font-size: 0.9rem;
                    transition: 0.2s;
                    display: inline-flex;
                    align-items: center;
                    gap: 8px;
                }
                .refresh-btn:hover {
                    background: #10b981;
                    color: #020617;
                    border-color: #10b981;
                }
                .kpi-row {
                    display: grid;
                    grid-template-columns: repeat(4, 1fr);
                    gap: 18px;
                    margin-bottom: 28px;
                }
                .kpi-card {
                    background: #0f172a;
                    border: 1px solid #1e293b;
                    border-radius: 14px;
                    padding: 22px 24px;
                }
                .kpi-label {
                    font-size: 0.75rem;
                    color: #64748b;
                    text-transform: uppercase;
                    letter-spacing: 0.08em;
                    margin-bottom: 10px;
                }
                .kpi-value {
                    font-size: 2rem;
                    font-weight: 800;
                }
                .kpi-sub {
                    font-size: 0.8rem;
                    color: #64748b;
                    margin-top: 4px;
                }
                .chart-row {
                    display: grid;
                    grid-template-columns: 1fr 340px;
                    gap: 20px;
                    margin-bottom: 28px;
                }
                .card {
                    background: #0f172a;
                    border: 1px solid #1e293b;
                    border-radius: 14px;
                    padding: 26px;
                }
                .card h3 { margin: 0 0 20px 0; font-size: 1rem; font-weight: 600; }
                .budget-big { font-size: 2.8rem; font-weight: 800; color: #10b981; }
                .budget-sub { color: #64748b; font-size: 0.85rem; margin: 8px 0 20px; }
                .hbar { height: 10px; border-radius: 5px; background: #1e293b; overflow: hidden; }
                .hbar-fill { height: 100%; border-radius: 5px; background: linear-gradient(90deg, #10b981, #38bdf8); transition: width 0.6s ease; }
                .node-table { width: 100%; border-collapse: collapse; font-size: 0.88rem; }
                .node-table th {
                    text-align: left;
                    padding: 12px 16px;
                    color: #64748b;
                    font-weight: 600;
                    font-size: 0.75rem;
                    text-transform: uppercase;
                    border-bottom: 1px solid #1e293b;
                }
                .node-table td { padding: 14px 16px; border-bottom: 1px solid #0f172a; }
                .node-table tr:hover td { background: rgba(255,255,255,0.02); }
                .status-dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; margin-right: 6px; }
                .status-dot.ACTIVE { background: #10b981; box-shadow: 0 0 6px #10b981; }
                .status-dot.STANDBY { background: #64748b; }
                .status-dot.BLACKLISTED { background: #ef4444; box-shadow: 0 0 6px #ef4444; }
                .minibar { height: 6px; border-radius: 3px; background: #1e293b; overflow: hidden; width: 80px; }
                .minibar-fill { height: 100%; border-radius: 3px; }
                .badge-provider {
                    font-size: 0.7rem;
                    padding: 2px 8px;
                    border-radius: 999px;
                    background: #1e293b;
                    color: #64748b;
                    border: 1px solid #1e293b;
                }
                .emergency-row { display: flex; justify-content: flex-end; margin-top: 24px; }
                .emergency-btn {
                    background: rgba(239,68,68,0.1);
                    border: 1px solid rgba(239,68,68,0.3);
                    color: #ef4444;
                    padding: 10px 24px;
                    border-radius: 8px;
                    cursor: pointer;
                    font-family: 'Outfit', sans-serif;
                    font-size: 0.9rem;
                    transition: 0.2s;
                }
                .emergency-btn:hover { background: rgba(239,68,68,0.25); }
                .ts { text-align: right; color: #64748b; font-size: 0.78rem; margin-top: 16px; }
                .provider-legend {
                    display: flex;
                    flex-direction: column;
                    gap: 10px;
                    margin-top: 20px;
                }
                .legend-item {
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                    font-size: 0.85rem;
                }
                .legend-color {
                    width: 12px;
                    height: 12px;
                    border-radius: 3px;
                    display: inline-block;
                }
                "#
            </style>

            <A href="/portal" class="back-link">"← 返回指挥门户"</A>

            <div class="header">
                <div>
                    <h1>"💰 Token 成本治理 "<span>"V4.6"</span></h1>
                    <div style="color: #64748b; font-size:0.85rem; margin-top:4px;">"实时对接 UsageTracker · 百炼 & 火山引擎双通道"</div>
                </div>
                <button class="refresh-btn" on:click=on_refresh disabled=probing>
                    <span>{move || if probing.get() { "🔄 刷新中..." } else { "刷新数据" }}</span>
                </button>
            </div>

            <Transition fallback=move || view! { <div style="color:#64748b;">"正在汇总云端配额与估算账单..."</div> }>
                {move || {
                    let nodes = stats_res.get().and_then(|res| res.ok().and_then(|resp| resp.ok.then(|| resp.data.nodes))).unwrap_or_default();
                    
                    let total_daily_tokens: u64 = nodes.iter().map(|n| n.daily_tokens).sum();
                    let total_daily_cost: f64 = nodes.iter().map(|n| n.cost_usd).sum();
                    let active_nodes = nodes.iter().filter(|n| n.status == "ACTIVE").count();
                    let blacklisted_nodes = nodes.iter().filter(|n| n.status == "BLACKLISTED").count();

                    // Calculate provider shares
                    let mut ppio_tokens = 0u64;
                    let mut volc_tokens = 0u64;
                    let mut bailian_tokens = 0u64;
                    let mut deepseek_tokens = 0u64;
                    let mut other_tokens = 0u64;

                    for n in &nodes {
                        let id_lower = n.id.to_lowercase();
                        let prov_lower = n.provider.to_lowercase();
                        if id_lower.contains("ppio") || prov_lower == "ppio" {
                            ppio_tokens += n.daily_tokens;
                        } else if id_lower.contains("volc") || id_lower.contains("doubao") || n.provider == "火山引擎" {
                            volc_tokens += n.daily_tokens;
                        } else if id_lower.contains("qwen") || id_lower.contains("bailian") || id_lower.contains("dashscope") || n.provider == "阿里云百炼" {
                            bailian_tokens += n.daily_tokens;
                        } else if id_lower.contains("deepseek") || n.provider == "DeepSeek" {
                            deepseek_tokens += n.daily_tokens;
                        } else {
                            other_tokens += n.daily_tokens;
                        }
                    }

                    let grand_total = (ppio_tokens + volc_tokens + bailian_tokens + deepseek_tokens + other_tokens) as f64;
                    let (ppio_pct, volc_pct, bailian_pct, ds_pct, other_pct) = if grand_total > 0.0 {
                        (ppio_tokens as f64 / grand_total * 100.0,
                         volc_tokens as f64 / grand_total * 100.0,
                         bailian_tokens as f64 / grand_total * 100.0,
                         deepseek_tokens as f64 / grand_total * 100.0,
                         other_tokens as f64 / grand_total * 100.0)
                    } else {
                        (0.0, 0.0, 0.0, 0.0, 0.0)
                    };

                    // Budget Execution
                    let budget_cap = 5.0f64;
                    let budget_pct = (total_daily_cost / budget_cap * 100.0).min(100.0);

                    // Top consuming node
                    let top_node = nodes.iter().max_by_key(|n| n.daily_tokens);
                    let top_node_id = top_node.map(|n| n.id.clone()).unwrap_or_else(|| "—".to_string());
                    let top_node_burnout = top_node.map(|n| match &n.burnout_rounds {
                        serde_json::Value::Number(num) => format!("{} 轮", num),
                        serde_json::Value::String(s) => if s == "∞" { "∞ 轮".to_string() } else { format!("{} 轮", s) },
                        _ => "—".to_string()
                    }).unwrap_or_else(|| "—".to_string());

                    view! {
                        <div>
                            
                            <div class="kpi-row">
                                <div class="kpi-card">
                                    <div class="kpi-label">"今日总消耗"</div>
                                    <div class="kpi-value" style="color:#38bdf8">{format_tokens(total_daily_tokens)}</div>
                                    <div class="kpi-sub">"Tokens (全节点)"</div>
                                </div>
                                <div class="kpi-card">
                                    <div class="kpi-label">"今日估算费用"</div>
                                    <div class="kpi-value" style="color:#10b981">{format!("${:.3}", total_daily_cost)}</div>
                                    <div class="kpi-sub">"USD (本地估算)"</div>
                                </div>
                                <div class="kpi-card">
                                    <div class="kpi-label">"活跃节点"</div>
                                    <div class="kpi-value" style="color:#10b981">{active_nodes}</div>
                                    <div class="kpi-sub">{blacklisted_nodes} " 个黑名单"</div>
                                </div>
                                <div class="kpi-card">
                                    <div class="kpi-label">"节点池规模"</div>
                                    <div class="kpi-value" style="color:#818cf8">{nodes.len()}</div>
                                    <div class="kpi-sub">"已注册 Endpoint"</div>
                                </div>
                            </div>

                            
                            <div class="chart-row">
                                <div class="card">
                                    <h3>"📊 供应商消耗占比 (今日实时)"</h3>
                                    <div style="display: flex; align-items: center; gap: 30px;">
                                        
                                        <div style="width: 150px; height: 150px;">
                                            <svg viewBox="0 0 36 36" style="transform: rotate(-90deg); width: 100%; height: 100%;">
                                                <circle cx="18" cy="18" r="15.915" fill="none" stroke="#1e293b" stroke-width="4.2"/>
                                                
                                                // PPIO segment (cyan)
                                                {if ppio_pct > 0.0 {
                                                    let stroke_dash = format!("{:.1} {:.1}", ppio_pct, 100.0 - ppio_pct);
                                                    Some(view! {
                                                        <circle cx="18" cy="18" r="15.915" fill="none" stroke="#38bdf8" stroke-width="4.2"
                                                                stroke-dasharray=stroke_dash stroke-dashoffset="0"/>
                                                    })
                                                } else { None }}

                                                // Volcengine segment (red)
                                                {if volc_pct > 0.0 {
                                                    let stroke_dash = format!("{:.1} {:.1}", volc_pct, 100.0 - volc_pct);
                                                    let offset = -ppio_pct;
                                                    Some(view! {
                                                        <circle cx="18" cy="18" r="15.915" fill="none" stroke="#ef4444" stroke-width="4.2"
                                                                stroke-dasharray=stroke_dash stroke-dashoffset=offset.to_string()/>
                                                    })
                                                } else { None }}

                                                // Bailian segment (green)
                                                {if bailian_pct > 0.0 {
                                                    let stroke_dash = format!("{:.1} {:.1}", bailian_pct, 100.0 - bailian_pct);
                                                    let offset = -(ppio_pct + volc_pct);
                                                    Some(view! {
                                                        <circle cx="18" cy="18" r="15.915" fill="none" stroke="#10b981" stroke-width="4.2"
                                                                stroke-dasharray=stroke_dash stroke-dashoffset=offset.to_string()/>
                                                    })
                                                } else { None }}

                                                // DeepSeek segment (purple/blue)
                                                {if ds_pct > 0.0 {
                                                    let stroke_dash = format!("{:.1} {:.1}", ds_pct, 100.0 - ds_pct);
                                                    let offset = -(ppio_pct + volc_pct + bailian_pct);
                                                    Some(view! {
                                                        <circle cx="18" cy="18" r="15.915" fill="none" stroke="#818cf8" stroke-width="4.2"
                                                                stroke-dasharray=stroke_dash stroke-dashoffset=offset.to_string()/>
                                                    })
                                                } else { None }}

                                                // Other segment (amber)
                                                {if other_pct > 0.0 {
                                                    let stroke_dash = format!("{:.1} {:.1}", other_pct, 100.0 - other_pct);
                                                    let offset = -(ppio_pct + volc_pct + bailian_pct + ds_pct);
                                                    Some(view! {
                                                        <circle cx="18" cy="18" r="15.915" fill="none" stroke="#fbbf24" stroke-width="4.2"
                                                                stroke-dasharray=stroke_dash stroke-dashoffset=offset.to_string()/>
                                                    })
                                                } else { None }}
                                            </svg>
                                        </div>

                                        <div class="provider-legend" style="flex: 1;">
                                            <div class="legend-item">
                                                <span style="display:flex; align-items:center; gap:8px;">
                                                    <span class="legend-color" style="background: #38bdf8;"></span>
                                                    <span>"PPIO"</span>
                                                </span>
                                                <span style="font-weight:600; font-family:monospace;">{format!("{:.1}% ({})", ppio_pct, format_tokens(ppio_tokens))}</span>
                                            </div>
                                            <div class="legend-item">
                                                <span style="display:flex; align-items:center; gap:8px;">
                                                    <span class="legend-color" style="background: #ef4444;"></span>
                                                    <span>"火山引擎"</span>
                                                </span>
                                                <span style="font-weight:600; font-family:monospace;">{format!("{:.1}% ({})", volc_pct, format_tokens(volc_tokens))}</span>
                                            </div>
                                            <div class="legend-item">
                                                <span style="display:flex; align-items:center; gap:8px;">
                                                    <span class="legend-color" style="background: #10b981;"></span>
                                                    <span>"阿里云百炼"</span>
                                                </span>
                                                <span style="font-weight:600; font-family:monospace;">{format!("{:.1}% ({})", bailian_pct, format_tokens(bailian_tokens))}</span>
                                            </div>
                                            <div class="legend-item">
                                                <span style="display:flex; align-items:center; gap:8px;">
                                                    <span class="legend-color" style="background: #818cf8;"></span>
                                                    <span>"DeepSeek"</span>
                                                </span>
                                                <span style="font-weight:600; font-family:monospace;">{format!("{:.1}% ({})", ds_pct, format_tokens(deepseek_tokens))}</span>
                                            </div>
                                            {if other_tokens > 0 {
                                                Some(view! {
                                                    <div class="legend-item">
                                                        <span style="display:flex; align-items:center; gap:8px;">
                                                            <span class="legend-color" style="background: #fbbf24;"></span>
                                                            <span>"其他"</span>
                                                        </span>
                                                        <span style="font-weight:600; font-family:monospace;">{format!("{:.1}% ({})", other_pct, format_tokens(other_tokens))}</span>
                                                    </div>
                                                })
                                            } else { None }}
                                        </div>
                                    </div>
                                </div>

                                <div class="card">
                                    <h3>"💸 今日预算执行"</h3>
                                    <div class="budget-big">{format!("${:.3}", total_daily_cost)}</div>
                                    <div class="budget-sub">{format!("预算上限: ${:.2} / 日 ({:.1}%)", budget_cap, budget_pct)}</div>
                                    <div class="hbar">
                                        <div class="hbar-fill" style=format!("width: {}%", budget_pct)></div>
                                    </div>
                                    <div style="margin-top:20px; color:#64748b; font-size:0.82rem;">
                                        <div style="display:flex;justify-content:space-between;margin-bottom:8px;">
                                            <span>"最高消耗节点"</span>
                                            <span style="color:#f8fafc">{top_node_id}</span>
                                        </div>
                                        <div style="display:flex;justify-content:space-between;">
                                            <span>"预计剩余可用"</span>
                                            <span style="color:#10b981">{top_node_burnout}</span>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            
                            <div class="card">
                                <h3>"🛡️ 全节点算力清单 (实时)"</h3>
                                <table class="node-table">
                                    <thead>
                                        <tr>
                                            <th>"节点 ID"</th>
                                            <th>"供应商"</th>
                                            <th>"状态"</th>
                                            <th>"今日 Tokens"</th>
                                            <th>"今日请求"</th>
                                            <th>"配额使用率"</th>
                                            <th>"今日费用(USD)"</th>
                                            <th>"健康分"</th>
                                            <th>"剩余轮次"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {nodes.into_iter().map(|n| {
                                            let bar_color = if n.quota_pct > 80.0 { "#ef4444" } else { "#10b981" };
                                            let burnout_val = match &n.burnout_rounds {
                                                serde_json::Value::Number(num) => format!("{}", num),
                                                serde_json::Value::String(s) => s.clone(),
                                                _ => "∞".to_string()
                                            };
                                            let burnout_color = if n.status == "BLACKLISTED" || burnout_val == "0" {
                                                "#ef4444"
                                            } else if burnout_val != "∞" && burnout_val.parse::<i32>().unwrap_or(999) < 20 {
                                                "#fbbf24"
                                            } else {
                                                "#10b981"
                                            };
                                            let stability_color = if n.stability >= 80 {
                                                "#10b981"
                                            } else if n.stability >= 50 {
                                                "#fbbf24"
                                            } else {
                                                "#ef4444"
                                            };

                                            view! {
                                                <tr>
                                                    <td style="font-family:monospace; font-size:0.82rem; color:#38bdf8">{n.id}</td>
                                                    <td><span class="badge-provider">{n.provider}</span></td>
                                                    <td>
                                                        <span class=format!("status-dot {}", n.status)></span>
                                                        <span>{n.status}</span>
                                                    </td>
                                                    <td>{format_tokens(n.daily_tokens)}</td>
                                                    <td>{n.daily_requests}</td>
                                                    <td>
                                                        <div style="display:flex;align-items:center;gap:8px;">
                                                            <div class="minibar">
                                                                <div class="minibar-fill" style=format!("width:{}%; background:{}", n.quota_pct.min(100.0), bar_color)></div>
                                                            </div>
                                                            <span style="font-size:0.78rem;color:#64748b">{n.quota_pct} "%"</span>
                                                        </div>
                                                    </td>
                                                    <td style="color:#10b981">{format!("${:.4}", n.cost_usd)}</td>
                                                    <td>
                                                        <div style="display:flex;align-items:center;gap:8px;">
                                                            <div class="minibar">
                                                                <div class="minibar-fill" style=format!("width:{}%; background:{}", n.stability, stability_color)></div>
                                                            </div>
                                                            <span style=format!("font-size:0.78rem;color:{}", stability_color)>{n.stability}</span>
                                                        </div>
                                                    </td>
                                                    <td style=format!("color:{}", burnout_color)>{burnout_val}</td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>

                            <div class="emergency-row">
                                <button class="emergency-btn" on:click=on_reset_blacklists>"⚡ 紧急恢复：清除全部黑名单"</button>
                            </div>
                        </div>
                    }
                }}
            </Transition>
        </div>
    }
}
