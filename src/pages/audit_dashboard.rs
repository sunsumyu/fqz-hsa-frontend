use leptos::*;
use leptos_router::A;

#[component]
pub fn AuditDashboardPage() -> impl IntoView {
    // Standard mock metrics
    let total_savings = "92.4%";
    let avg_latency = "18.5s";
    let total_tokens = "124,582";
    let total_cost = "$0.12";
    let last_updated = "更新于: 2026-06-21 02:28";

    // Chart 1: Latency breakdown data
    let cases = vec!["QA-01", "QA-02", "QA-03", "QA-04", "QA-05", "QA-06"];
    let planner_data = vec![2.1, 3.2, 2.5, 4.1, 1.8, 4.5];
    let coder_data = vec![8.5, 12.1, 7.8, 15.2, 6.4, 10.2];
    let reporter_data = vec![1.2, 2.4, 1.5, 2.1, 1.1, 2.0];

    // Compute max stacked sum to scale SVG height
    let mut max_sum = 0.0f64;
    for i in 0..6 {
        let sum = planner_data[i] + coder_data[i] + reporter_data[i];
        if sum > max_sum {
            max_sum = sum;
        }
    }
    let chart_height = 150.0;
    let scale_y = if max_sum > 0.0 { chart_height / (max_sum * 1.1) } else { 1.0 };

    // Chart 2: Radar chart data (7 dimensions, score out of 10)
    let radar_labels = vec!["Success", "Recall", "Precision", "Faithful", "Relevance", "Profess.", "Interpret"];
    let radar_scores = vec![9.5, 8.8, 9.2, 9.8, 9.4, 9.0, 9.5];
    let radar_cx = 150.0;
    let radar_cy = 150.0;
    let radar_max_r = 100.0;

    // Helper to calculate SVG points for radar polygon
    let get_radar_points = move || {
        let mut points = String::new();
        let count = radar_scores.len();
        for i in 0..count {
            let angle = (i as f64) * (2.0 * std::f64::consts::PI / (count as f64)) - std::f64::consts::FRAC_PI_2;
            let r = radar_max_r * (radar_scores[i] / 10.0);
            let x = radar_cx + r * angle.cos();
            let y = radar_cy + r * angle.sin();
            points.push_str(&format!("{:.1},{:.1} ", x, y));
        }
        points
    };

    // Calculate background radar grid circles or polygons
    let get_grid_polygon = move |level: f64| {
        let mut points = String::new();
        let count = 7;
        for i in 0..count {
            let angle = (i as f64) * (2.0 * std::f64::consts::PI / (count as f64)) - std::f64::consts::FRAC_PI_2;
            let r = radar_max_r * level;
            let x = radar_cx + r * angle.cos();
            let y = radar_cy + r * angle.sin();
            points.push_str(&format!("{:.1},{:.1} ", x, y));
        }
        points
    };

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
                <div id="last-updated">{last_updated}</div>
            </div>

            
            <div class="stats-grid">
                <div class="card">
                    <div class="card-title">"上下文节省率 (Ctx Savings)"</div>
                    <div class="card-value" id="total-savings">{total_savings}</div>
                    <div style="color: #22c55e; font-size: 0.8rem; margin-top: 5px;">"↑ 12.5% vs Q2"</div>
                </div>
                <div class="card">
                    <div class="card-title">"平均响应耗时 (Avg Latency)"</div>
                    <div class="card-value" id="avg-latency">{avg_latency}</div>
                    <div style="color: #f59e0b; font-size: 0.8rem; margin-top: 5px;">"稳定 (±0.2s)"</div>
                </div>
                <div class="card">
                    <div class="card-title">"Token 消耗总计 (Total Tokens)"</div>
                    <div class="card-value" id="total-tokens">{total_tokens}</div>
                </div>
                <div class="card">
                    <div class="card-title">"预估审计成本 (Est. Cost)"</div>
                    <div class="card-value" id="total-cost">{total_cost}</div>
                </div>
            </div>

            
            <div class="chart-container">
                <div class="card">
                    <h3 style="margin-top:0;">"📈 审计耗时分布 (Latency Breakdown)"</h3>
                    
                    
                    <div style="width: 100%; height: 260px; padding-top: 20px;">
                        <svg viewBox="0 0 600 220" style="width:100%; height:100%;">
                            
                            <line x1="50" y1="20" x2="550" y2="20" stroke="#334155" stroke-dasharray="4"/>
                            <line x1="50" y1="70" x2="550" y2="70" stroke="#334155" stroke-dasharray="4"/>
                            <line x1="50" y1="120" x2="550" y2="120" stroke="#334155" stroke-dasharray="4"/>
                            <line x1="50" y1="170" x2="550" y2="170" stroke="#334155" stroke-dasharray="4"/>
                            
                            
                            <line x1="50" y1="170" x2="550" y2="170" stroke="#475569" stroke-width="2"/>
                            
                            
                            {cases.into_iter().enumerate().map(|(i, name)| {
                                let p = planner_data[i];
                                let c = coder_data[i];
                                let r = reporter_data[i];
                                
                                let p_h = p * scale_y;
                                let c_h = c * scale_y;
                                let r_h = r * scale_y;
                                
                                let x = 80 + i * 80;
                                let bar_width = 36;
                                
                                // Stack coordinates
                                let p_y = 170.0 - p_h;
                                let c_y = p_y - c_h;
                                let r_y = c_y - r_h;
                                
                                view! {
                                    <g>
                                        
                                        <rect x=x y=p_y width=bar_width height=p_h fill="#38bdf8"/>
                                        
                                        <rect x=x y=c_y width=bar_width height=c_h fill="#818cf8"/>
                                        
                                        <rect x=x y=r_y width=bar_width height=r_h fill="#c084fc"/>
                                        
                                        
                                        <text x=(x + bar_width / 2) y="190" fill="#94a3b8" font-size="12" text-anchor="middle">{name}</text>
                                    </g>
                                }
                            }).collect_view()}
                            
                            
                            <g transform="translate(100, 210)">
                                <rect x="0" y="0" width="12" height="12" fill="#38bdf8"/>
                                <text x="18" y="10" fill="#f8fafc" font-size="11">"Planner"</text>
                                
                                <rect x="120" y="0" width="12" height="12" fill="#818cf8"/>
                                <text x="138" y="10" fill="#f8fafc" font-size="11">"Coder"</text>
                                
                                <rect x="240" y="0" width="12" height="12" fill="#c084fc"/>
                                <text x="258" y="10" fill="#f8fafc" font-size="11">"Reporter"</text>
                            </g>
                        </svg>
                    </div>
                </div>

                <div class="card" style="display:flex; flex-direction:column; align-items:center;">
                    <h3 style="margin-top:0; align-self: flex-start;">"💊 维度评分分布"</h3>
                    
                    
                    <div style="width: 100%; max-width: 300px; height: 300px;">
                        <svg viewBox="0 0 300 300" style="width:100%; height:100%;">
                            
                            <polygon points=get_grid_polygon(1.0) fill="none" stroke="#334155" stroke-width="1"/>
                            <polygon points=get_grid_polygon(0.8) fill="none" stroke="#1e293b" stroke-dasharray="2"/>
                            <polygon points=get_grid_polygon(0.6) fill="none" stroke="#1e293b" stroke-dasharray="2"/>
                            <polygon points=get_grid_polygon(0.4) fill="none" stroke="#1e293b" stroke-dasharray="2"/>
                            <polygon points=get_grid_polygon(0.2) fill="none" stroke="#1e293b" stroke-dasharray="2"/>
                            
                            
                            {radar_labels.clone().into_iter().enumerate().map(|(i, label)| {
                                let angle = (i as f64) * (2.0 * std::f64::consts::PI / 7.0) - std::f64::consts::FRAC_PI_2;
                                let x2 = radar_cx + radar_max_r * angle.cos();
                                let y2 = radar_cy + radar_max_r * angle.sin();
                                
                                // Text placement offset
                                let offset_x = angle.cos() * 18.0;
                                let offset_y = angle.sin() * 10.0;
                                let text_anchor = if angle.cos() > 0.1 {
                                    "start"
                                } else if angle.cos() < -0.1 {
                                    "end"
                                } else {
                                    "middle"
                                };
                                
                                view! {
                                    <g>
                                        <line x1=radar_cx y1=radar_cy x2=x2 y2=y2 stroke="#334155"/>
                                        <text 
                                            x=(x2 + offset_x) 
                                            y=(y2 + offset_y + 4.0) 
                                            fill="#f8fafc" 
                                            font-size="10" 
                                            text-anchor=text_anchor
                                        >
                                            {label}
                                        </text>
                                    </g>
                                }
                            }).collect_view()}
                            
                            
                            <polygon 
                                points=get_radar_points() 
                                fill="rgba(56, 189, 248, 0.2)" 
                                stroke="#38bdf8" 
                                stroke-width="2"
                            />
                        </svg>
                    </div>
                </div>
            </div>

            
            <div class="card" style="margin-top: 30px;">
                <h3>"📋 详细审计 Case 追踪 (Case Trace)"</h3>
                <table>
                    <thead>
                        <tr>
                            <th>"Case ID"</th>
                            <th>"任务状态"</th>
                            <th>"耗时 (s)"</th>
                            <th>"Token 数"</th>
                            <th>"节省率"</th>
                            <th>"节点占比 (P/C/R/J)"</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr>
                            <td>"QA-01"</td>
                            <td><span class="badge badge-success">"COMPLETED"</span></td>
                            <td>"15.2"</td>
                            <td>"8,452"</td>
                            <td>"94.2%"</td>
                            <td>"2.1 | 8.5 | 1.2 | 3.4"</td>
                        </tr>
                        <tr>
                            <td>"QA-06"</td>
                            <td><span class="badge badge-success">"COMPLETED"</span></td>
                            <td>"22.1"</td>
                            <td>"12,140"</td>
                            <td>"91.8%"</td>
                            <td>"4.5 | 10.2 | 2.0 | 5.4"</td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </div>
    }
}
