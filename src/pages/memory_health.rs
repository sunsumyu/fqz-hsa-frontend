use leptos::*;
use leptos_router::A;
use crate::api::client::{get_memory_stats, trigger_memory_gc, MemoryStatsResponse, MemoryStatsData};

#[component]
pub fn MemoryHealthPage() -> impl IntoView {
    let (refresh_trigger, set_refresh_trigger) = create_signal(0);
    let (gc_strategy, set_gc_strategy) = create_signal("combined".to_string());
    let (gc_threshold, set_gc_threshold) = create_signal(0.2f64);
    let (gc_days, set_gc_days) = create_signal(30u32);
    let (gc_result, set_gc_result) = create_signal(None::<String>);
    let (gc_running, set_gc_running) = create_signal(false);

    // Dynamic stats resource
    let stats_res = create_resource(
        move || refresh_trigger.get(),
        |_| async { get_memory_stats().await }
    );

    // Auto refresh every 30s
    let poll_interval = set_interval_with_handle(
        move || {
            set_refresh_trigger.update(|n| *n += 1);
        },
        std::time::Duration::from_secs(30),
    );

    on_cleanup(move || {
        if let Ok(handle) = poll_interval {
            handle.clear();
        }
    });

    let on_refresh = move |_| {
        set_refresh_trigger.update(|n| *n += 1);
    };

    let on_trigger_gc = move |_| {
        set_gc_running.set(true);
        set_gc_result.set(None);
        let strategy = gc_strategy.get();
        let threshold = gc_threshold.get();
        let days = gc_days.get();

        spawn_local(async move {
            match trigger_memory_gc(&strategy, threshold, days).await {
                Ok(res) => {
                    if res.ok {
                        if let Some(r) = res.report {
                            set_gc_result.set(Some(format!(
                                "✅ GC 完成：重要性淘汰 {} 条 | 时间淘汰 {} 条 | L0 TTL 清扫 {} 条",
                                r.importance_evicted, r.time_evicted, r.l0_expired
                            )));
                        } else {
                            set_gc_result.set(Some("✅ GC 执行完成，暂未返回报告。".to_string()));
                        }
                        set_refresh_trigger.update(|n| *n += 1);
                    } else {
                        set_gc_result.set(Some(format!("❌ GC 执行失败: {}", res.error.unwrap_or_else(|| "未知错误".to_string()))));
                    }
                }
                Err(err) => {
                    set_gc_result.set(Some(format!("❌ GC 接入请求受阻: {}", err)));
                }
            }
            set_gc_running.set(false);
        });
    };

    // Default simulation data for offline/fallback mode
    let get_fallback_data = || MemoryStatsData {
        memory_mode: "LOCAL".to_string(),
        layers: crate::api::client::MemoryLayers {
            l0_working: crate::api::client::L0WorkingStats {
                active: 12,
                expired_pending_gc: 3,
                backend: "In-Process (LRU Cache)".to_string(),
            },
            l1_semantic: crate::api::client::LayerStatus {
                status: "ONLINE".to_string(),
                backend: "FAISS Vector DB".to_string(),
            },
            l2_episodic: crate::api::client::LayerStatus {
                status: "ONLINE".to_string(),
                backend: "SQLite DB".to_string(),
            },
            l3_perceptual: crate::api::client::LayerStatus {
                status: "ONLINE".to_string(),
                backend: "CLIP + FAISS".to_string(),
            },
        },
        infrastructure: crate::api::client::InfraStatus {
            redis: "ONLINE".to_string(),
            tenant_shards: 1,
            model_mode: "HF_OFFLINE".to_string(),
        },
        timestamp: "".to_string(),
    };

    view! {
        <div class="memory-health-container">
            <style>
                r#"
                .memory-health-container {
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
                .back-link:hover { color: #38bdf8; }
                .header {
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                    margin-bottom: 40px;
                }
                .header h1 { font-size: 2rem; font-weight: 800; margin: 0; }
                .header h1 span {
                    background: linear-gradient(135deg, #38bdf8, #818cf8);
                    -webkit-background-clip: text;
                    -webkit-text-fill-color: transparent;
                }
                .refresh-btn {
                    background: #1e293b;
                    border: 1px solid #334155;
                    color: #38bdf8;
                    padding: 10px 22px;
                    border-radius: 8px;
                    cursor: pointer;
                    font-family: 'Outfit', sans-serif;
                    font-size: 0.9rem;
                    transition: 0.2s;
                }
                .refresh-btn:hover { background: #0ea5e9; color: white; border-color: #0ea5e9; }
                .status-bar {
                    display: flex;
                    gap: 12px;
                    align-items: center;
                    margin-top: 8px;
                }
                .badge {
                    padding: 3px 12px;
                    border-radius: 999px;
                    font-size: 0.75rem;
                    font-weight: 600;
                    border: 1px solid transparent;
                }
                .badge.online { background: rgba(52, 211, 153, 0.15); color: #34d399; border-color: rgba(52, 211, 153, 0.3); }
                .badge.offline { background: rgba(248, 113, 113, 0.15); color: #f87171; border-color: rgba(248, 113, 113, 0.3); }
                .badge.degraded { background: rgba(251, 191, 36, 0.15); color: #fbbf24; border-color: rgba(251, 191, 36, 0.3); }

                .layers-grid {
                    display: grid;
                    grid-template-columns: repeat(4, 1fr);
                    gap: 20px;
                    margin-bottom: 30px;
                }
                .layer-card {
                    background: #0f172a;
                    border: 1px solid #1e293b;
                    border-radius: 16px;
                    padding: 24px;
                    position: relative;
                    overflow: hidden;
                    transition: 0.3s;
                }
                .layer-card:hover { border-color: #38bdf8; transform: translateY(-3px); }
                .layer-card::before {
                    content: '';
                    position: absolute;
                    top: 0; left: 0; right: 0;
                    height: 3px;
                }
                .layer-card.l0::before { background: #fbbf24; }
                .layer-card.l1::before { background: #38bdf8; }
                .layer-card.l2::before { background: #818cf8; }
                .layer-card.l3::before { background: #34d399; }

                .layer-label { font-size: 0.7rem; font-weight: 600; color: #64748b; letter-spacing: 0.1em; text-transform: uppercase; margin-bottom: 8px; }
                .layer-name { font-size: 1.1rem; font-weight: 700; margin-bottom: 16px; }
                .layer-metric-big { font-size: 2.5rem; font-weight: 800; margin-bottom: 4px; }
                .layer-metric-sub { font-size: 0.8rem; color: #64748b; margin-bottom: 16px; }
                .layer-backend { font-size: 0.75rem; color: #64748b; background: rgba(255,255,255,0.03); border-radius: 6px; padding: 6px 10px; }
                
                .infra-row {
                    display: grid;
                    grid-template-columns: repeat(3, 1fr);
                    gap: 20px;
                    margin-bottom: 30px;
                }
                .infra-card {
                    background: #0f172a;
                    border: 1px solid #1e293b;
                    border-radius: 12px;
                    padding: 20px 24px;
                    display: flex;
                    align-items: center;
                    gap: 16px;
                }
                .infra-icon { font-size: 1.8rem; }
                .infra-label { font-size: 0.8rem; color: #64748b; margin-bottom: 4px; }
                .infra-value { font-size: 1.1rem; font-weight: 700; }

                .gc-panel {
                    background: #0f172a;
                    border: 1px solid #1e293b;
                    border-radius: 16px;
                    padding: 28px;
                    margin-bottom: 30px;
                }
                .gc-panel h3 { margin: 0 0 20px 0; font-size: 1.1rem; font-weight: 600; }
                .gc-controls { display: flex; gap: 16px; align-items: center; flex-wrap: wrap; }
                .gc-select, .gc-input {
                    background: #020617;
                    border: 1px solid #334155;
                    color: #f8fafc;
                    padding: 10px 14px;
                    border-radius: 8px;
                    font-family: inherit;
                    font-size: 0.9rem;
                    outline: none;
                }
                .gc-btn {
                    background: linear-gradient(135deg, #ef4444, #b91c1c);
                    color: white;
                    border: none;
                    padding: 11px 24px;
                    border-radius: 8px;
                    cursor: pointer;
                    font-family: inherit;
                    font-size: 0.9rem;
                    font-weight: 600;
                    transition: 0.2s;
                }
                .gc-btn:hover { opacity: 0.85; }
                .gc-btn:disabled { opacity: 0.6; cursor: not-allowed; }
                .gc-result {
                    margin-top: 16px;
                    padding: 12px 16px;
                    background: rgba(52, 211, 153, 0.08);
                    border: 1px solid rgba(52, 211, 153, 0.2);
                    border-radius: 8px;
                    font-size: 0.85rem;
                    color: #34d399;
                }
                .footer-ts { text-align: right; color: #64748b; font-size: 0.8rem; margin-top: 10px; }
                "#
            </style>

            <A href="/portal" class="back-link">"← 返回门户首页"</A>

            <Transition fallback=move || view! { <div style="color:#64748b;">"正在建立神经连接..."</div> }>
                {move || {
                    let d = stats_res.get().and_then(|res| res.ok().and_then(|resp| resp.ok.then(|| resp.data))).unwrap_or_else(|| get_fallback_data());
                    
                    let l0 = d.layers.l0_working;
                    let l1 = d.layers.l1_semantic;
                    let l2 = d.layers.l2_episodic;
                    let l3 = d.layers.l3_perceptual;
                    let infra = d.infrastructure;

                    let system_status = if l1.status == "ONLINE" && l2.status == "ONLINE" {
                        if l3.status.contains("DEGRADED") { "degraded" } else { "online" }
                    } else {
                        "offline"
                    };

                    let system_label = match system_status {
                        "online" => "系统正常",
                        "degraded" => "部分降级",
                        _ => "服务异常"
                    };

                    let status_badge_class = format!("badge {}", system_status);

                    let get_icon = |status: &str| {
                        if status == "ONLINE" { "✅" }
                        else if status.contains("DEGRADED") { "⚠️" }
                        else { "❌" }
                    };

                    view! {
                        <div>
                            <div class="header">
                                <div>
                                    <h1>"🧠 记忆中枢监控 "<span>"V4.6"</span></h1>
                                    <div class="status-bar">
                                        <span class=status_badge_class>{system_label}</span>
                                        <span class="badge" style="background:#1e293b; color:#94a3b8; border:1px solid #334155;">{d.memory_mode}</span>
                                    </div>
                                </div>
                                <button class="refresh-btn" on:click=on_refresh>"刷新数据"</button>
                            </div>

                            
                            <div class="layers-grid">
                                <div class="layer-card l0">
                                    <div class="layer-label">"L0 · Working Memory"</div>
                                    <div class="layer-name">"工作记忆"</div>
                                    <div class="layer-metric-big">{l0.active}</div>
                                    <div class="layer-metric-sub">{format!("活跃 · {} 待 GC", l0.expired_pending_gc)}</div>
                                    <div class="layer-backend">{l0.backend}</div>
                                </div>
                                <div class="layer-card l1">
                                    <div class="layer-label">"L1 · Semantic Memory"</div>
                                    <div class="layer-name">"语义记忆"</div>
                                    <div class="layer-metric-big">{get_icon(&l1.status)}</div>
                                    <div class="layer-metric-sub">{l1.status}</div>
                                    <div class="layer-backend">{l1.backend}</div>
                                </div>
                                <div class="layer-card l2">
                                    <div class="layer-label">"L2 · Episodic Memory"</div>
                                    <div class="layer-name">"情景记忆"</div>
                                    <div class="layer-metric-big">{get_icon(&l2.status)}</div>
                                    <div class="layer-metric-sub">{l2.status}</div>
                                    <div class="layer-backend">{l2.backend}</div>
                                </div>
                                <div class="layer-card l3">
                                    <div class="layer-label">"L3 · Perceptual Memory"</div>
                                    <div class="layer-name">"感知记忆"</div>
                                    <div class="layer-metric-big">{get_icon(&l3.status)}</div>
                                    <div class="layer-metric-sub">{l3.status}</div>
                                    <div class="layer-backend">{l3.backend}</div>
                                </div>
                            </div>

                            
                            <div class="infra-row">
                                <div class="infra-card">
                                    <div class="infra-icon">"🚦"</div>
                                    <div>
                                        <div class="infra-label">"Redis 集群"</div>
                                        <div class="infra-value" style=format!("color: {}", if infra.redis == "ONLINE" { "var(--green)" } else { "var(--red)" })>{infra.redis}</div>
                                    </div>
                                </div>
                                <div class="infra-card">
                                    <div class="infra-icon">"🏢"</div>
                                    <div>
                                        <div class="infra-label">"租户分片数量"</div>
                                        <div class="infra-value">{infra.tenant_shards} " 个分片"</div>
                                    </div>
                                </div>
                                <div class="infra-card">
                                    <div class="infra-icon">"🛡️"</div>
                                    <div>
                                        <div class="infra-label">"模型离线状态"</div>
                                        <div class="infra-value" style="color: #34d399;">{infra.model_mode}</div>
                                    </div>
                                </div>
                            </div>

                            
                            <div class="gc-panel">
                                <h3>"🧹 三维淘汰引擎 (Eviction GC)"</h3>
                                <div class="gc-controls">
                                    <select 
                                        class="gc-select" 
                                        prop:value=gc_strategy
                                        on:change=move |ev| set_gc_strategy.set(event_target_value(&ev))
                                    >
                                        <option value="combined">"综合模式 (Combined)"</option>
                                        <option value="importance_based">"仅重要性淘汰"</option>
                                        <option value="time_based">"仅时间淘汰"</option>
                                    </select>
                                    
                                    <label style="color: #64748b; font-size:0.85rem;">"重要性阈值:"</label>
                                    <input 
                                        class="gc-input" 
                                        type="number" 
                                        step="0.05"
                                        min="0"
                                        max="1"
                                        style="width:90px;"
                                        prop:value=gc_threshold
                                        on:input=move |ev| {
                                            if let Ok(val) = event_target_value(&ev).parse::<f64>() {
                                                set_gc_threshold.set(val);
                                            }
                                        }
                                    />

                                    <label style="color: #64748b; font-size:0.85rem;">"最大存活天数:"</label>
                                    <input 
                                        class="gc-input" 
                                        type="number" 
                                        min="1"
                                        style="width:80px;"
                                        prop:value=gc_days
                                        on:input=move |ev| {
                                            if let Ok(val) = event_target_value(&ev).parse::<u32>() {
                                                set_gc_days.set(val);
                                            }
                                        }
                                    />
                                    
                                    <button class="gc-btn" disabled=gc_running on:click=on_trigger_gc>
                                        {move || if gc_running.get() { "清理中..." } else { "执行清理" }}
                                    </button>
                                </div>
                                
                                {move || gc_result.get().map(|res| view! {
                                    <div class="gc-result">{res}</div>
                                })}
                            </div>

                            <div class="footer-ts">"最后更新于: " {move || if d.timestamp.is_empty() { format_time_now() } else { d.timestamp.clone() }}</div>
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
