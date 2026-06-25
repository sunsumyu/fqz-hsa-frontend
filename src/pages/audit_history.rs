use leptos::*;
use leptos_router::A;

#[component]
pub fn AuditHistoryPage() -> impl IntoView {
    // Selection state for baseline and selected versions
    let (selected_ver_a, set_selected_ver_a) = create_signal("bench_7dim_20260514_1800.json".to_string());
    let (selected_ver_b, set_selected_ver_b) = create_signal("bench_7dim_20260515_2241.json".to_string());

    view! {
        <div class="audit-history-container">
            <style>
                r#"
                .audit-history-container {
                    background-color: #020617;
                    color: #f8fafc;
                    min-height: 100vh;
                    padding: 40px;
                    font-family: 'Outfit', sans-serif;
                }
                .header {
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                    border-bottom: 1px solid #1e293b;
                    padding-bottom: 15px;
                }
                .back-btn {
                    text-decoration: none;
                    color: #94a3b8;
                    font-size: 0.9rem;
                    display: inline-flex;
                    align-items: center;
                    gap: 6px;
                }
                .back-btn:hover { color: #818cf8; }
                .compare-box {
                    margin-top: 40px;
                    padding: 30px;
                    background: #0f172a;
                    border-radius: 16px;
                    border: 2px dashed #334155;
                }
                .stat-diff { font-weight: 700; color: #22c55e; margin-left: 10px; }
                .history-list { margin-top: 30px; display: flex; flex-direction: column; gap: 15px; }
                .history-card { 
                    background: #0f172a; 
                    padding: 20px; 
                    border-radius: 12px; 
                    border: 1px solid #1e293b; 
                    display: flex; 
                    justify-content: space-between;
                    align-items: center;
                    transition: 0.3s;
                }
                .history-card:hover { border-color: #818cf8; background: #1e293b; }
                .action-btn {
                    background: #818cf8;
                    border: none;
                    color: white;
                    padding: 8px 15px;
                    border-radius: 6px;
                    cursor: pointer;
                    font-weight: 600;
                }
                .action-btn.secondary {
                    background: #334155;
                }
                "#
            </style>

            <div class="header">
                <h1 style="margin:0;">"🕒 审计历史与版本对比"</h1>
                <A href="/portal" class="back-btn">"← 返回指挥门户"</A>
            </div>

            
            <div class="compare-box">
                <h3>"🔍 版本性能对比 (Delta Analysis)"</h3>
                <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 50px;">
                    <div>
                        <p style="color: #94a3b8;">"基准版本 (Baseline)"</p>
                        <div style="font-size: 1.2rem; font-weight: 600; color: #38bdf8;">{move || selected_ver_a.get()}</div>
                        <div style="margin-top: 15px; font-size: 0.95rem;">
                            "Token 节省率: " <strong style="font-size: 1.1rem; color: #f8fafc;">"78.4%"</strong>
                        </div>
                        <div style="margin-top: 5px; font-size: 0.95rem;">
                            "平均审计耗时: " <strong style="font-size: 1.1rem; color: #f8fafc;">"20.6s"</strong>
                        </div>
                    </div>
                    <div style="border-left: 1px solid #334155; padding-left: 50px;">
                        <p style="color: #94a3b8;">"当前版本 (Selected)"</p>
                        <div style="font-size: 1.2rem; font-weight: 600; color: #818cf8;">{move || selected_ver_b.get()}</div>
                        <div style="margin-top: 15px; font-size: 0.95rem;">
                            "Token 节省率: " <strong style="font-size: 1.1rem;">"92.4%"</strong>
                            <span class="stat-diff">"↑ 14.0% (架构重构增益)"</span>
                        </div>
                        <div style="margin-top: 5px; font-size: 0.95rem;">
                            "平均审计耗时: " <strong style="font-size: 1.1rem;">"18.5s"</strong>
                            <span class="stat-diff">"↓ 2.1s (性能优化)"</span>
                        </div>
                    </div>
                </div>
            </div>

            
            <div class="history-list">
                <h3 style="margin: 20px 0 10px 0;">"📂 历史测试记录 (History Logs)"</h3>
                
                
                <div class="history-card">
                    <div>
                        <div style="font-weight: 700; font-size: 1.05rem;">"bench_7dim_20260515_2241.json (当前)"</div>
                        <div style="color: #94a3b8; font-size: 0.85rem; margin-top: 4px;">"2026-06-20 22:41 | 4 Cases | Memory V3 Enabled"</div>
                    </div>
                    <div>
                        {move || {
                            let is_b = selected_ver_b.get() == "bench_7dim_20260515_2241.json";
                            view! {
                                <button 
                                    class=if is_b { "action-btn" } else { "action-btn secondary" }
                                    on:click=move |_| set_selected_ver_b.set("bench_7dim_20260515_2241.json".to_string())
                                >
                                    {if is_b { "★ 已选中对比" } else { "选中为当前" }}
                                </button>
                            }
                        }}
                    </div>
                </div>

                
                <div class="history-card">
                    <div>
                        <div style="font-weight: 700; font-size: 1.05rem;">"bench_7dim_20260514_1800.json"</div>
                        <div style="color: #94a3b8; font-size: 0.85rem; margin-top: 4px;">"2026-06-19 18:00 | 4 Cases | Legacy Static Schema"</div>
                    </div>
                    <div>
                        {move || {
                            let is_a = selected_ver_a.get() == "bench_7dim_20260514_1800.json";
                            view! {
                                <button 
                                    class=if is_a { "action-btn" } else { "action-btn secondary" }
                                    on:click=move |_| set_selected_ver_a.set("bench_7dim_20260514_1800.json".to_string())
                                >
                                    {if is_a { "★ 已选中对比" } else { "选中为基准" }}
                                </button>
                            }
                        }}
                    </div>
                </div>
            </div>
        </div>
    }
}
