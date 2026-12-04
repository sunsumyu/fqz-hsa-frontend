use leptos::*;
use leptos_router::A;
use crate::api::client::{get_eval_runs, get_usage_stats, EvalRunSummaryItem, UsageStatsData};
use crate::utils::format::format_tokens;

fn format_timestamp_display(ts: &str) -> String {
    let cleaned = ts.replace('T', " ");
    if cleaned.len() >= 19 {
        format!("更新于: {}", &cleaned[..19])
    } else if !cleaned.is_empty() {
        format!("更新于: {}", cleaned)
    } else {
        "更新于: --".to_string()
    }
}

fn radar_polygon_points(scores: &[f64], cx: f64, cy: f64, max_r: f64) -> String {
    let mut points = String::new();
    let count = scores.len().max(1);
    for (i, score) in scores.iter().enumerate() {
        let angle = (i as f64) * (2.0 * std::f64::consts::PI / (count as f64)) - std::f64::consts::FRAC_PI_2;
        let clamped = score.clamp(0.0, 1.0);
        let r = max_r * clamped;
        let x = cx + r * angle.cos();
        let y = cy + r * angle.sin();
        points.push_str(&format!("{:.1},{:.1} ", x, y));
    }
    points
}

fn radar_grid_polygon(count: usize, level: f64, cx: f64, cy: f64, max_r: f64) -> String {
    let mut points = String::new();
    let n = count.max(3);
    for i in 0..n {
        let angle = (i as f64) * (2.0 * std::f64::consts::PI / (n as f64)) - std::f64::consts::FRAC_PI_2;
        let r = max_r * level;
        let x = cx + r * angle.cos();
        let y = cy + r * angle.sin();
        points.push_str(&format!("{:.1},{:.1} ", x, y));
    }
    points
}

#[component]
pub fn AuditDashboardPage() -> impl IntoView {
    let (refresh_trigger, set_refresh_trigger) = create_signal(0usize);
    let stats_res = create_resource(
        move || refresh_trigger.get(),
        |_| async { get_usage_stats().await },
    );
    let eval_res = create_resource(
        move || refresh_trigger.get(),
        |_| async { get_eval_runs(1).await },
    );

    let poll_interval = set_interval_with_handle(
        move || set_refresh_trigger.update(|n| *n += 1),
        std::time::Duration::from_secs(20),
    );
    on_cleanup(move || {
        if let Ok(handle) = poll_interval {
            handle.clear();
        }
    });

    view! {
        <div class="audit-dashboard-container">
            <style>
                r#"
                .audit-dashboard-container {
                    background-color: #0f172a;
                    color: #f8fafc;
                    min-height: 100vh;
                    padding: 40px;
                    font-family: 'Outfit', sans-serif;
                }
                .back-link {
                    color: #94a3b8;
                    text-decoration: none;
                    font-size: 0.9rem;
                    display: inline-flex;
                    align-items: center;
                    gap: 6px;
                    margin-bottom: 24px;
                    transition: 0.2s;
                }
                .back-link:hover { color: #38bdf8; }
                .header {
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                    padding-bottom: 20px;
                    border-bottom: 1px solid #334155;
                }
                .stats-grid {
                    display: grid;
                    grid-template-columns: repeat(4, 1fr);
                    gap: 20px;
                    margin-top: 30px;
                }
                .card {
                    background: #1e293b;
                    padding: 20px;
                    border-radius: 12px;
                    box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.1);
                }
                .card-title {
                    color: #94a3b8;
                    font-size: 0.875rem;
                    margin-bottom: 10px;
                }
                .card-value {
                    font-size: 1.5rem;
                    font-weight: 700;
                }
                .chart-container {
                    margin-top: 30px;
                    display: grid;
                    grid-template-columns: 2fr 1fr;
                    gap: 20px;
                }
                table {
                    width: 100%;
                    border-collapse: collapse;
                    margin-top: 20px;
                    background: #1e293b;
                    border-radius: 8px;
                    overflow: hidden;
                }
                th, td {
                    padding: 12px 15px;
                    text-align: left;
                    border-bottom: 1px solid #334155;
                }
                th {
                    background: #334155;
                    color: #38bdf8;
                    text-transform: uppercase;
                    font-size: 0.75rem;
                }
                .badge {
                    padding: 4px 8px;
                    border-radius: 4px;
                    font-size: 0.75rem;
                    font-weight: 600;
                }
                .badge-success { background: #065f46; color: #34d399; }
                .badge-warning { background: #78350f; color: #fbbf24; }
                "#
            </style>

            <A href="/portal" class="back-link">"← 返回指挥门户"</A>

            <div class="header">
                <h1 style="margin: 0;">"性能监控看板 "<span style="font-size: 0.5em; color: #94a3b8;">"v2.0 Industrial"</span></h1>
                <div style="display: flex; align-items: center; gap: 12px;">
                    <div id="last-updated" style="color: #94a3b8; font-size: 0.9rem;">
                        {move || match stats_res.get() {
                            Some(Ok(resp)) => format_timestamp_display(&resp.data.timestamp),
                            Some(Err(_)) => "更新于: 获取失败".to_string(),
                            None => "更新于: 加载中...".to_string(),
                        }}
                    </div>
                    <button
                        type="button"
                        on:click=move |_| set_refresh_trigger.update(|n| *n += 1)
                        style="background: #1e293b; color: #38bdf8; border: 1px solid #334155; padding: 6px 12px; border-radius: 6px; font-size: 0.85rem; cursor: pointer;"
                    >
                        "刷新"
                    </button>
                </div>
            </div>

            {move || match stats_res.get() {
                None => view! {
                    <div class="card" style="margin-top: 30px; text-align: center; color: #94a3b8;">
                        "正在加载实时监控指标..."
                    </div>
                }.into_view(),
                Some(Err(err)) => view! {
                    <div class="card" style="margin-top: 30px; color: #fca5a5; border: 1px solid #7f1d1d;">
                        {"实时指标拉取失败: "}{err}
                    </div>
                }.into_view(),
                Some(Ok(resp)) => {
                    let data: UsageStatsData = resp.data;
                    let total_all_tokens: u64 = data.nodes.iter().map(|n| n.total_tokens).sum();
                    let lat_samples: Vec<u32> = data.nodes.iter().filter(|n| n.avg_latency_ms > 0).map(|n| n.avg_latency_ms).collect();
                    let avg_latency_display = if lat_samples.is_empty() {
                        "0.00s".to_string()
                    } else {
                        let mean_ms = lat_samples.iter().map(|&v| v as f64).sum::<f64>() / (lat_samples.len() as f64);
                        format!("{:.2}s", mean_ms / 1000.0)
                    };
                    let total_nodes = data.nodes.len();
                    let active_nodes = data.active_nodes;
                    let blacklisted_nodes = data.blacklisted_nodes;
                    let total_daily_tokens = data.total_daily_tokens;
                    let total_cost_str = format!("${:.4}", data.total_daily_cost_usd);
                    let today_str = data.today.clone();

                    let mut chart_nodes = data.nodes.clone();
                    chart_nodes.sort_by(|a, b| b.total_tokens.cmp(&a.total_tokens));
                    let top_nodes: Vec<_> = chart_nodes.iter().take(6).cloned().collect();
                    let max_lat_ms = top_nodes.iter().map(|n| n.avg_latency_ms).max().unwrap_or(1000).max(100) as f64;

                    view! {
                        <>
                        <div class="stats-grid">
                            <div class="card">
                                <div class="card-title">"活跃算力节点 (Active Nodes)"</div>
                                <div class="card-value" id="active-nodes">{format!("{} / {}", active_nodes, total_nodes)}</div>
                                <div style="color: #94a3b8; font-size: 0.8rem; margin-top: 5px;">{format!("黑名单熔断: {} 个", blacklisted_nodes)}</div>
                            </div>
                            <div class="card">
                                <div class="card-title">"平均响应耗时 (Avg Latency)"</div>
                                <div class="card-value" id="avg-latency">{avg_latency_display}</div>
                                <div style="color: #38bdf8; font-size: 0.8rem; margin-top: 5px;">"实时滑动窗口统计"</div>
                            </div>
                            <div class="card">
                                <div class="card-title">"Token 消耗总计 (Total Tokens)"</div>
                                <div class="card-value" id="total-tokens">{format_tokens(total_all_tokens)}</div>
                                <div style="color: #94a3b8; font-size: 0.8rem; margin-top: 5px;">{format!("今日消耗: {}", format_tokens(total_daily_tokens))}</div>
                            </div>
                            <div class="card">
                                <div class="card-title">"今日预估成本 (Est. Cost)"</div>
                                <div class="card-value" id="total-cost">{total_cost_str}</div>
                                <div style="color: #94a3b8; font-size: 0.8rem; margin-top: 5px;">{format!("统计日期: {}", today_str)}</div>
                            </div>
                        </div>

                        <div class="chart-container">
                            <div class="card">
                                <h3 style="margin-top:0;">"📈 算力节点平均响应耗时分布 (ms)"</h3>
                                <div style="width: 100%; height: 260px; padding-top: 20px;">
                                    <svg viewBox="0 0 600 220" style="width:100%; height:100%;">
                                        <line x1="50" y1="20" x2="550" y2="20" stroke="#334155" stroke-dasharray="4"/>
                                        <line x1="50" y1="70" x2="550" y2="70" stroke="#334155" stroke-dasharray="4"/>
                                        <line x1="50" y1="120" x2="550" y2="120" stroke="#334155" stroke-dasharray="4"/>
                                        <line x1="50" y1="170" x2="550" y2="170" stroke="#475569" stroke-width="2"/>
                                        {top_nodes.into_iter().enumerate().map(|(i, node)| {
                                            let bar_h = ((node.avg_latency_ms as f64) / max_lat_ms) * 140.0;
                                            let x = 75 + i * 82;
                                            let bar_width = 40;
                                            let y = 170.0 - bar_h;
                                            let short_name = if node.id.len() > 10 {
                                                format!("{}…", &node.id[..9])
                                            } else {
                                                node.id.clone()
                                            };
                                            let lat_label = format!("{}ms", node.avg_latency_ms);
                                            view! {
                                                <g>
                                                    <rect x=x y=y width=bar_width height=bar_h fill="#38bdf8" rx="4"/>
                                                    <text x=x + bar_width / 2 y=y - 6.0 fill="#cbd5e1" font-size="10" text-anchor="middle">{lat_label}</text>
                                                    <text x=x + bar_width / 2 y="190" fill="#94a3b8" font-size="10" text-anchor="middle">{short_name}</text>
                                                </g>
                                            }
                                        }).collect_view()}
                                    </svg>
                                </div>
                            </div>

                            <div class="card" style="display:flex; flex-direction:column; align-items:center;">
                                {move || {
                                    let latest_run: Option<EvalRunSummaryItem> = match eval_res.get() {
                                        Some(Ok(resp)) if resp.ok => resp.data.runs.into_iter().next(),
                                        _ => None,
                                    };
                                    match latest_run {
                                        Some(run) => {
                                            let s = &run.summary;
                                            let completion = s.task_completion_rate.clamp(0.0, 1.0);
                                            let tool_rate = s.tool_final_success_rate.unwrap_or(0.0).clamp(0.0, 1.0);
                                            let citation_faith = (1.0 - s.citation_hallucination_rate).clamp(0.0, 1.0);
                                            let numeric_acc = (1.0 - s.numeric_hallucination_rate).clamp(0.0, 1.0);
                                            let hallucination_free = (1.0 - s.hallucination_rate).clamp(0.0, 1.0);
                                            let dims = vec![
                                                ("Completion", completion),
                                                ("Tool Pass", tool_rate),
                                                ("Citation", citation_faith),
                                                ("Numeric", numeric_acc),
                                                ("Faithful", hallucination_free),
                                            ];
                                            let scores: Vec<f64> = dims.iter().map(|(_, v)| *v).collect();
                                            let cx = 180.0;
                                            let cy = 155.0;
                                            let max_r = 88.0;
                                            let poly_points = radar_polygon_points(&scores, cx, cy, max_r);
                                            let gate_color = if run.gate_passed { "#10b981" } else { "#f59e0b" };
                                            let gate_text = if run.gate_passed { "GATE PASSED" } else { "GATE FAILED" };
                                            let meta_text = format!(
                                                "{} · {}/{} 通过 · {}",
                                                run.suite_name,
                                                s.passed_cases,
                                                s.total_cases,
                                                run.created_at.replace('T', " ").chars().take(19).collect::<String>()
                                            );
                                            view! {
                                                <div style="width:100%; display:flex; justify-content:space-between; align-items:center; gap:8px;">
                                                    <h3 style="margin:0;">"🎯 质量基准维度 (Eval)"</h3>
                                                    <span style=format!("font-size:0.75rem; font-weight:700; color:{};", gate_color)>{gate_text}</span>
                                                </div>
                                                <div style="width: 100%; max-width: 360px; height: 270px;">
                                                    <svg viewBox="0 0 360 300" style="width:100%; height:100%;">
                                                        <polygon points=radar_grid_polygon(5, 1.0, cx, cy, max_r) fill="none" stroke="#334155" stroke-width="1"/>
                                                        <polygon points=radar_grid_polygon(5, 0.8, cx, cy, max_r) fill="none" stroke="#1e293b" stroke-dasharray="2"/>
                                                        <polygon points=radar_grid_polygon(5, 0.6, cx, cy, max_r) fill="none" stroke="#1e293b" stroke-dasharray="2"/>
                                                        <polygon points=radar_grid_polygon(5, 0.4, cx, cy, max_r) fill="none" stroke="#1e293b" stroke-dasharray="2"/>
                                                        <polygon points=radar_grid_polygon(5, 0.2, cx, cy, max_r) fill="none" stroke="#1e293b" stroke-dasharray="2"/>
                                                        {dims.into_iter().enumerate().map(|(i, (label, val))| {
                                                            let angle = (i as f64) * (2.0 * std::f64::consts::PI / 5.0) - std::f64::consts::FRAC_PI_2;
                                                            let x2 = cx + max_r * angle.cos();
                                                            let y2 = cy + max_r * angle.sin();
                                                            let offset_x = angle.cos() * 16.0;
                                                            let offset_y = angle.sin() * 14.0;
                                                            let text_anchor = if angle.cos() > 0.1 { "start" } else if angle.cos() < -0.1 { "end" } else { "middle" };
                                                            let text_label = format!("{} {:.0}%", label, val * 100.0);
                                                            view! {
                                                                <g>
                                                                    <line x1=cx y1=cy x2=x2 y2=y2 stroke="#334155"/>
                                                                    <text x=x2 + offset_x y=y2 + offset_y + 4.0 fill="#f8fafc" font-size="10" text-anchor=text_anchor>{text_label}</text>
                                                                </g>
                                                            }
                                                        }).collect_view()}
                                                        <polygon points=poly_points fill="rgba(56, 189, 248, 0.2)" stroke="#38bdf8" stroke-width="2"/>
                                                    </svg>
                                                </div>
                                                <div style="color:#94a3b8; font-size:0.78rem; text-align:center;">{meta_text}</div>
                                            }.into_view()
                                        }
                                        None => {
                                            view! {
                                                <h3 style="margin-top:0; align-self: flex-start;">"🎯 质量基准维度 (Eval)"</h3>
                                                <div style="flex:1; display:flex; align-items:center; justify-content:center; color:#94a3b8; font-size:0.9rem; text-align:center; padding:40px 16px;">
                                                    "暂无持久化评测记录（可通过评测工作台或 CI 门禁生成）"
                                                </div>
                                            }.into_view()
                                        }
                                    }
                                }}
                            </div>
                        </div>

                        <div class="card" style="margin-top: 30px;">
                            <h3>"📋 算力节点实时消耗明细 (Live Nodes)"</h3>
                            <table>
                                <thead>
                                    <tr>
                                        <th>"节点 ID"</th>
                                        <th>"供应商"</th>
                                        <th>"状态"</th>
                                        <th>"平均耗时 (ms)"</th>
                                        <th>"今日 / 累计 Token"</th>
                                        <th>"健康分 / 今日成本"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {chart_nodes.into_iter().map(|node| {
                                        let badge_class = if node.status == "BLACKLISTED" { "badge badge-warning" } else { "badge badge-success" };
                                        let token_str = format!("{} / {}", format_tokens(node.daily_tokens), format_tokens(node.total_tokens));
                                        let health_cost = format!("{}% | ${:.4}", node.stability, node.cost_usd);
                                        view! {
                                            <tr>
                                                <td>{node.id}</td>
                                                <td>{node.provider}</td>
                                                <td><span class=badge_class>{node.status}</span></td>
                                                <td>{node.avg_latency_ms}</td>
                                                <td>{token_str}</td>
                                                <td>{health_cost}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                        </>
                    }.into_view()
                }
            }}
        </div>
    }
}
