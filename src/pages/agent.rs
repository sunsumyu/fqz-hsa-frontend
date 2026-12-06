use leptos::*;
use std::collections::VecDeque;
use std::rc::Rc;
use std::cell::RefCell;
use crate::utils::audit_markdown::render_markdown;
use crate::api::agent_session::{AgentEvent, ProtocolDecoder};


#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = processPalacePacket)]
    fn process_palace_packet(packet: &str);
}

// 模拟空实现的宏，防止非 WASM 环境报错
#[cfg(not(target_arch = "wasm32"))]
fn process_palace_packet(_: &str) {}

fn format_local_hms() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        let d = js_sys::Date::new_0();
        return format!("{:02}:{:02}:{:02}", d.get_hours(), d.get_minutes(), d.get_seconds());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        "00:00:00".to_string()
    }
}

fn current_epoch_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        return js_sys::Date::now();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0.0
    }
}

#[component]
pub fn AgentPage() -> impl IntoView {
    let (disable_security_mask, set_disable_security_mask) = use_context::<(ReadSignal<bool>, WriteSignal<bool>)>()
        .expect("Security mask context must be provided");

    // 注意：body 的 no-security-mask 类切换已移至 App 组件（V182.0）
    // 此处仅消费信号，不再重复操作 body class

    let (active_session_id, set_active_session_id) = create_signal(crate::api::client::get_or_create_session_id());
    let (sessions_refresh, set_sessions_refresh) = create_signal(0usize);

    let (input_val, set_input_val) = create_signal(String::new());
    let initial_session_id = active_session_id.get_untracked();
    let msg_id_counter = create_rw_signal(1usize);
    let alloc_msg_id = move || {
        let mut next_id = 0usize;
        msg_id_counter.update(|c| {
            *c += 1;
            next_id = *c;
        });
        next_id
    };
    
    // [V4.2.5] 升级为 RwSignal 以强制触发 UI 响应，特别针对 Edge 浏览器渲染优化
    let messages = create_rw_signal(vec![
        (1usize, "ai".to_string(), create_rw_signal("你好！我是您的智能稽核助手。我可以帮您分析医疗数据、识别潜在欺诈风险，或者为您起草稽核报告。".to_string())),
    ]);
    
    let (loading, set_loading) = create_signal(false);
    // 会话流代数令牌：切换历史会话或新建对话时递增，使旧流自动退出而不阻塞或串台
    let stream_gen = create_rw_signal(0usize);
    
    // [V4.5.8] 消息排队系统：支持在回答时连续输入
    let (pending_queue, set_pending_queue) = create_signal(VecDeque::<String>::new());
    
    // 强制清理缓存标志：启动日志
    create_effect(move |_| {
        logging::log!(">>> [SYSTEM] 智能稽核 WASM V4.2.5 (加固版) 载入成功");
    });
    
    // 模型选择状态
    let (selected_model, set_selected_model) = create_signal(None::<String>);
    // [V15.5] 实时业务逻辑状态显示与步骤时间线
    let (current_status, set_current_status) = create_signal(String::from("系统待命中"));
    let process_steps = create_rw_signal(Vec::<String>::new());
    let message_steps = create_rw_signal(std::collections::HashMap::<usize, Vec<String>>::new());
    let message_timestamps = create_rw_signal(std::collections::HashMap::<usize, String>::new());
    // 右侧辅助栏默认折叠，释放主阅读画布宽度
    let (show_side_panel, set_show_side_panel) = create_signal(false);
    let models_res = create_resource(|| (), |_| async { crate::api::client::get_models().await });
    
    // 获取会话历史资源与左侧会话列表
    let history_res = create_resource(|| (), |_| async { crate::api::client::get_history().await });
    let sessions_res = create_resource(
        move || sessions_refresh.get(),
        |_| async { crate::api::client::list_sessions(Some("audit")).await },
    );

    // 滚动锚点
    let chat_history_ref = create_node_ref::<leptos::html::Div>();

    let scroll_to_bottom = move || {
        // 使用 .get_untracked() 避免在非响应式回调中触发告警
        if let Some(el) = chat_history_ref.get_untracked() {
            el.set_scroll_top(el.scroll_height());
        }
    };

    let start_new_chat = move || {
        stream_gen.update(|g| *g += 1);
        set_loading.set(false);
        logging::log!(">>> [UI] 创建新对话会话...");
        let new_id = crate::api::client::reset_session_id();
        set_active_session_id.set(new_id);
        let welcome_id = alloc_msg_id();
        messages.set(vec![
            (welcome_id, "ai".to_string(), create_rw_signal("你好！我是您的智能稽核助手。我可以帮您分析医疗数据、识别潜在欺诈风险，或者为您起草稽核报告。".to_string())),
        ]);
        set_current_status.set("系统待命中".to_string());
        process_steps.set(Vec::new());
        message_steps.update(|m| m.clear());
        message_timestamps.update(|m| m.clear());
        set_pending_queue.set(VecDeque::new());
        set_sessions_refresh.update(|n| *n += 1);
    };

    let switch_session = move |sid: String| {
        if sid == active_session_id.get_untracked() {
            return;
        }
        stream_gen.update(|g| *g += 1);
        set_loading.set(false);
        set_pending_queue.set(VecDeque::new());
        crate::api::client::set_session_id(&sid);
        set_active_session_id.set(sid.clone());
        set_current_status.set("正在加载历史对话...".to_string());
        process_steps.set(Vec::new());
        message_steps.update(|m| m.clear());
        message_timestamps.update(|m| m.clear());
        spawn_local(async move {
            let res = crate::api::client::get_session_messages(&sid).await;
            if active_session_id.get_untracked() != sid {
                return;
            }
            match res {
                Ok(history) if !history.is_empty() => {
                    let msgs = history
                        .into_iter()
                        .map(|m| (alloc_msg_id(), m.role, create_rw_signal(m.content)))
                        .collect::<Vec<_>>();
                    messages.set(msgs);
                    request_animation_frame(move || scroll_to_bottom());
                }
                _ => {
                    let welcome_id = alloc_msg_id();
                    messages.set(vec![
                        (welcome_id, "ai".to_string(), create_rw_signal("你好！我是您的智能稽核助手。我可以帮您分析医疗数据、识别潜在欺诈风险，或者为您起草稽核报告。".to_string())),
                    ]);
                }
            }
            set_current_status.set("系统待命中".to_string());
        process_steps.set(Vec::new());
        message_steps.update(|m| m.clear());
        message_timestamps.update(|m| m.clear());
        });
    };

    // 当历史记录加载完成时，同步到 messages 信号
    create_effect(move |_| {
        if let Some(Ok(history)) = history_res.get() {
            if !history.is_empty() {
                // 仅在仍处于初始会话、未切换/新建对话且未发送新提问时同步历史，防止覆盖新对话
                let can_sync = active_session_id.get_untracked() == initial_session_id
                    && stream_gen.get_untracked() == 0
                    && messages.with_untracked(|m| m.len() <= 1);
                if can_sync {
                    let msgs = history.into_iter()
                        .map(|m| {
                            // [V15.6] 角色归一化：由于后端 API 已收敛 role，这里仅做格式适配
                            (alloc_msg_id(), m.role, create_rw_signal(m.content))
                        }).collect::<Vec<_>>();
                    
                    messages.set(msgs);
                    
                    // 加载历史后滚动到底部
                    request_animation_frame(move || scroll_to_bottom());
                }
            }
        }
    });

    // --- [V4.2 Intervention] 干预状态 ---
    let (selected_checkpoint, set_selected_checkpoint) = create_signal(None::<(String, String)>);
    let (intervention_input, set_intervention_input) = create_signal(String::new());

    // --- [V4.5] Token 限额引导切换 ---
    let (token_error_suggest, set_token_error_suggest) = create_signal(None::<String>);

    // --- [V228.0] 引文溯源抽屉状态 ---
    let (citation_drawer_open, set_citation_drawer_open) = create_signal(false);
    let (citation_loading, set_citation_loading) = create_signal(false);
    let (active_citation, set_active_citation) = create_signal(None::<Result<crate::api::client::CitationDetail, String>>);

    let open_citation = move |cid: String| {
        set_citation_drawer_open.set(true);
        set_citation_loading.set(true);
        set_active_citation.set(None);
        spawn_local(async move {
            let res = crate::api::client::get_citation_detail(&cid).await;
            set_active_citation.set(Some(res));
            set_citation_loading.set(false);
        });
    };
    
    // 绑定 3D 引擎的回调
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = window)]
        fn onMemPalaceIntervention(id: &str, version: &str);
    }

    create_effect(move |_| {
        let callback = Closure::wrap(Box::new(move |id: String, version: String| {
            web_sys::console::log_2(&"Intervention triggered for:".into(), &id.clone().into());
            set_selected_checkpoint.set(Some((id, version)));
        }) as Box<dyn FnMut(String, String)>);
        
        let window = web_sys::window().unwrap();
        let _ = js_sys::Reflect::set(&window, &"onMemPalaceIntervention".into(), callback.as_ref());
        callback.forget();
    });

    // --- 核心对话处理逻辑封装与自驱动队列系统 ---
    let process_message_ref: Rc<RefCell<Option<Box<dyn Fn(String)>>>> = Rc::new(RefCell::new(None));
    let process_message_runner = process_message_ref.clone();

    let process_message = {
        let runner_clone = process_message_runner.clone();
        move |msg: String| {
            let req_start_ms = current_epoch_ms();
            let ask_hms = format_local_hms();
            set_loading.set(true);
            set_current_status.set(String::from("正在分析审计诉求..."));
            process_steps.set(vec![format!("[{}] 正在分析审计诉求...", ask_hms)]);

            let user_id = alloc_msg_id();
            let ai_id = alloc_msg_id();
            message_timestamps.update(|m| {
                m.insert(user_id, ask_hms);
            });

            let user_sig = create_rw_signal(msg.clone());
            let ai_sig = create_rw_signal(String::new());

            // 原子性推入用户提问与 AI 占位气泡，确保响应式视图同步挂载
            messages.update(|msgs| {
                msgs.push((user_id, "user".to_string(), user_sig));
                msgs.push((ai_id, "ai".to_string(), ai_sig));
            });

            request_animation_frame(move || scroll_to_bottom());

            let msg_static = msg.clone();
            let next_runner = runner_clone.clone();
            let my_gen = stream_gen.get_untracked();

            spawn_local(async move {
                use futures::StreamExt;
                let model_id_snapshot = selected_model.get_untracked();

                match crate::api::client::post_chat_stream(&msg_static, model_id_snapshot).await {
                    Ok(mut stream) => {
                        let mut decoder = ProtocolDecoder::new();

                        while let Some(chunk_result) = stream.next().await {
                            if stream_gen.get_untracked() != my_gen {
                                return;
                            }
                            if let Err(e) = &chunk_result {
                                ai_sig.update(|s| s.push_str(&format!("\n\n> [!CAUTION]\n> **网络通信中断**: {}", e)));
                            }
                            if let Ok(chunk) = chunk_result {
                                let events = decoder.decode_chunk(&chunk);
                                for ev in events {
                                    match ev {
                                        AgentEvent::TextChunk(txt) => {
                                            ai_sig.update(|s| s.push_str(&txt));
                                            request_animation_frame(move || scroll_to_bottom());
                                        }
                                        AgentEvent::StatusUpdate(status_text) => {
                                            set_current_status.set(status_text.clone());
                                            process_steps.update(|steps| {
                                                let trimmed = status_text.trim();
                                                let last_body = steps.last().map(|s| {
                                                    s.split_once("] ").map(|(_, body)| body).unwrap_or(s.as_str())
                                                });
                                                if !trimmed.is_empty() && last_body != Some(trimmed) {
                                                    steps.push(format!("[{}] {}", format_local_hms(), trimmed));
                                                }
                                            });
                                            request_animation_frame(move || scroll_to_bottom());
                                        }
                                        AgentEvent::OutOfToken(suggestion) => {
                                            set_token_error_suggest.set(Some(suggestion));
                                        }
                                        AgentEvent::PalacePacket(packet) => {
                                            process_palace_packet(&packet);
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        }

                        if stream_gen.get_untracked() != my_gen {
                            return;
                        }
                        if let Some(AgentEvent::TextChunk(tail)) = decoder.flush() {
                            ai_sig.update(|s| s.push_str(&tail));
                            request_animation_frame(move || scroll_to_bottom());
                        }
                    }
                    Err(e) => {
                        if stream_gen.get_untracked() != my_gen {
                            return;
                        }
                        let err_str = e.to_string();
                        let error_feedback = if err_str.contains("403") {
                            "[审计权限异常]: 当前模型额度已耗尽 (403)，请切换模型。".to_string()
                        } else if err_str.contains("429") {
                            "[限流保护]: 请求频率过高 (429)，请稍后重试或切换模型。".to_string()
                        } else if err_str.contains("SystemMessage") {
                            "[对话协议冲突]: 系统状态同步异常，请刷新页面重新开始。".to_string()
                        } else if err_str.contains("Network") || err_str.contains("网络") {
                            "[网络中断]: 无法连接到推理引擎，请检查网络连接后重试。".to_string()
                        } else {
                            format!("[系统逻辑中断]: {}", err_str)
                        };
                        ai_sig.set(error_feedback);
                    }
                }

                let elapsed_s = ((current_epoch_ms() - req_start_ms) / 1000.0).max(0.0);
                let reply_ts = format!("{} · 耗时 {:.1}s", format_local_hms(), elapsed_s);
                message_timestamps.update(|m| {
                    m.insert(ai_id, reply_ts);
                });
                let final_steps = process_steps.get_untracked();
                if !final_steps.is_empty() {
                    message_steps.update(|m| {
                        m.insert(ai_id, final_steps);
                    });
                }
                set_loading.set(false);
                set_current_status.set(String::from("系统待命中"));
                set_sessions_refresh.update(|n| *n += 1);
                request_animation_frame(move || scroll_to_bottom());

                // 队列推进：若存在排队消息，直接出队消费
                let mut next_msg = None;
                set_pending_queue.update(|q| next_msg = q.pop_front());
                if let Some(next) = next_msg {
                    if let Some(f) = next_runner.borrow().as_ref() {
                        f(next);
                    }
                }
            });
        }
    };

    *process_message_runner.borrow_mut() = Some(Box::new(process_message));

    let handle_send: Rc<dyn Fn()> = Rc::new({
        let runner = process_message_ref.clone();
        move || {
            let msg = input_val.get_untracked().trim().to_string();
            if !msg.is_empty() {
                set_input_val.set(String::new());
                if loading.get_untracked() {
                    set_pending_queue.update(|q| q.push_back(msg));
                } else {
                    if let Some(f) = runner.borrow().as_ref() {
                        f(msg);
                    }
                }
            }
        }
    });

    let on_submit_send = handle_send.clone();
    let on_token_modal_send = handle_send.clone();

    const QUICK_PROMPTS: [(&str, &str); 4] = [
        ("风险点识别", "请帮我识别当前医疗结算数据中的高风险异常点，按涉案金额排序列出关键证据。"),
        ("同类案例比对", "请检索与跨院高频购药或分解住院相关的历史典型违规案例，并对比核查要点。"),
        ("合规性初筛", "请依据《医疗保障基金使用监督管理条例》对当前疑点线索做合规性初筛并列出适用条款。"),
        ("生成笔录草稿", "请根据本次稽核分析结果，生成一份结构完整的医保稽核调查笔录草稿。"),
    ];

    view! {
        <div class="page-container" style="background: #000c17; padding: 24px; height: 100%; display: flex; flex-direction: column; box-sizing: border-box; overflow: hidden;">
            <header class="page-header" style="background: transparent; border: none; padding: 0 0 14px 0; display: flex; align-items: center; justify-content: space-between; gap: 16px;">
                // 左侧标题与主操作
                <h2 style="font-size: 22px; font-weight: 700; color: #f8fafc; display: flex; align-items: center; gap: 14px; margin: 0; white-space: nowrap; flex-shrink: 0;">
                    "智能稽核助手"
                    <button 
                        type="button"
                        on:click=move |_| start_new_chat()
                        style="background: #1890ff; color: white; border: none; padding: 6px 14px; border-radius: 8px; font-size: 13px; font-weight: 600; cursor: pointer; display: flex; align-items: center; gap: 4px; transition: all 0.2s; box-shadow: 0 2px 6px rgba(37,99,235,0.25); white-space: nowrap; flex-shrink: 0;"
                        on:mouse_over=move |e| { let _ = event_target::<web_sys::HtmlElement>(&e).style().set_property("background", "#40a9ff"); }
                        on:mouse_out=move |e| { let _ = event_target::<web_sys::HtmlElement>(&e).style().set_property("background", "#1890ff"); }
                    >
                        "新对话"
                    </button>
                </h2>
                
                // 右侧单行控制组（克制浅色风格，移除调试 HUD 与冗余状态胶囊）
                <div style="display: flex; align-items: center; gap: 10px; flex-wrap: nowrap; flex-shrink: 0; margin-left: auto;">
                    // 模型选择下拉框
                    <div class="model-selector" style="background: #001529; padding: 5px 12px; border-radius: 8px; border: 1px solid #13304d; display: flex; align-items: center; gap: 8px; flex-shrink: 0;">
                        <span style="font-size: 13px; color: #94a3b8; white-space: nowrap;">"算力模型:"</span>
                        <select 
                            style="border: none; background: #001529; font-size: 13px; color: #e2e8f0; font-weight: 600; cursor: pointer; outline: none; white-space: nowrap; color-scheme: dark;"
                            prop:value=move || selected_model.get().unwrap_or_else(|| "auto".to_string())
                            on:change=move |e| {
                                let val = event_target_value(&e);
                                if val == "auto" {
                                    set_selected_model.set(None);
                                } else {
                                    set_selected_model.set(Some(val));
                                }
                            }
                        >
                            <option value="auto">"自动路由 (智能切换)"</option>
                            <Suspense fallback=move || view! { <option disabled=true>"加载中..."</option> }>
                                {move || models_res.get().map(|res| {
                                    match res {
                                        Ok(models) => models.into_iter().map(|m| {
                                            let display_name = if !m.is_available {
                                                format!("{} ({})", m.name, m.status_msg)
                                            } else {
                                                m.name.clone()
                                            };
                                            let is_disabled = !m.is_available;
                                            view! { 
                                                <option 
                                                    value=move || m.id.clone() 
                                                    prop:disabled=is_disabled
                                                    style=move || if is_disabled { "color: #64748b; background: #001529;" } else { "color: #e2e8f0; background: #001529;" }
                                                >
                                                    {display_name}
                                                </option> 
                                            }
                                        }).collect_view(),
                                        Err(_) => view! { <option disabled=true>"列表获取请求受阻"</option> }.into_view()
                                    }
                                })}
                            </Suspense>
                        </select>
                    </div>

                    // 单一克制业务状态指示器
                    <div style="font-size: 13px; color: #94a3b8; background: #001529; padding: 5px 12px; border-radius: 8px; border: 1px solid #13304d; display: flex; align-items: center; gap: 6px; white-space: nowrap; flex-shrink: 0;">
                        {move || if loading.get() {
                            view! { <i class="el-icon-loading" style="font-size: 13px; color: #1890ff;"></i> }.into_view()
                        } else {
                            view! { <span style="width: 7px; height: 7px; border-radius: 50%; background: #22c55e; display: inline-block;"></span> }.into_view()
                        }}
                        <span style="font-weight: 500;">{move || current_status.get()}</span>
                    </div>

                    // 收纳至顶栏右侧，避免悬浮在对话区域右上角遮挡正文
                    <button
                        type="button"
                        class="side-panel-toggle-btn"
                        style="padding: 5px 12px; border: 1px solid #13304d;"
                        on:click=move |_| set_show_side_panel.update(|v| *v = !*v)
                    >
                        {move || if show_side_panel.get() { "收起辅助栏 »" } else { "« 展开辅助栏" }}
                    </button>
                </div>
            </header>

            <div class="agent-container" style="flex: 1; min-height: 0; height: auto;">
                <aside class="agent-history-side" style="width: 240px; flex-shrink: 0; background: #001529; border-radius: 12px; border: 1px solid #13304d; box-shadow: 0 2px 12px rgba(0,0,0,0.35); display: flex; flex-direction: column; overflow: hidden; z-index: 1; position: relative;">
                    <div style="padding: 12px 14px; border-bottom: 1px solid #13304d; display: flex; align-items: center; justify-content: space-between;">
                        <span style="font-size: 14px; font-weight: 700; color: #e2e8f0;">"历史对话"</span>
                        <button
                            type="button"
                            on:click=move |_| set_sessions_refresh.update(|n| *n += 1)
                            style="border: 1px solid #13304d; background: #13304d; color: #94a3b8; font-size: 11px; padding: 2px 8px; border-radius: 6px; cursor: pointer;"
                        >
                            "刷新"
                        </button>
                    </div>
                    <div style="flex: 1; overflow-y: auto; padding: 10px; display: flex; flex-direction: column; gap: 6px;">
                        {move || {
                            match sessions_res.get() {
                                None => view! {
                                    <div style="padding: 16px 8px; font-size: 12px; color: #94a3b8; text-align: center;">"正在加载历史对话..."</div>
                                }.into_view(),
                                Some(Err(_)) => view! {
                                    <div style="padding: 12px 8px; font-size: 12px; color: #ef4444; text-align: center;">"历史会话加载失败"</div>
                                }.into_view(),
                                Some(Ok(list)) => {
                                    let cur_sid = active_session_id.get();
                                    let has_current = list.iter().any(|s| s.session_id == cur_sid);
                                    view! {
                                        <>
                                            {(!has_current).then(|| view! {
                                                <div style="padding: 10px 12px; border-radius: 8px; background: rgba(37,99,235,0.18); border: 1px solid #1d4ed8;">
                                                    <div style="font-size: 13px; font-weight: 600; color: #93c5fd; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">"新对话（当前草稿）"</div>
                                                    <div style="font-size: 11px; color: #60a5fa; margin-top: 2px;">"发送首条消息后自动保存"</div>
                                                </div>
                                            })}
                                            {if list.is_empty() && has_current {
                                                view! { <div style="padding: 16px 8px; font-size: 12px; color: #94a3b8; text-align: center;">"暂无历史对话"</div> }.into_view()
                                            } else {
                                                list.into_iter().map(|s| {
                                                    let sid_click = s.session_id.clone();
                                                    let sid_del = s.session_id.clone();
                                                    let is_active = s.session_id == cur_sid;
                                                    let title_txt = if s.title.trim().is_empty() { "新对话".to_string() } else { s.title.clone() };
                                                    let preview_txt = if s.last_message_preview.trim().is_empty() {
                                                        format!("{} 条消息", s.message_count)
                                                    } else {
                                                        s.last_message_preview.clone()
                                                    };
                                                    let time_txt = crate::utils::format::format_session_time(&s.updated_at);
                                                    let item_style = if is_active {
                                                        "padding: 10px 12px; border-radius: 8px; background: rgba(37,99,235,0.18); border: 1px solid #1d4ed8; cursor: pointer; display: flex; align-items: flex-start; justify-content: space-between; gap: 6px;"
                                                    } else {
                                                        "padding: 10px 12px; border-radius: 8px; background: #0a2038; border: 1px solid transparent; cursor: pointer; display: flex; align-items: flex-start; justify-content: space-between; gap: 6px;"
                                                    };
                                                    view! {
                                                        <div style=item_style on:click=move |_| switch_session(sid_click.clone())>
                                                            <div style="min-width: 0; flex: 1;">
                                                                <div style="font-size: 13px; font-weight: 600; color: #e2e8f0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">{title_txt}</div>
                                                                <div style="font-size: 11px; color: #64748b; margin-top: 3px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">{preview_txt}</div>
                                                                {(!time_txt.is_empty()).then(|| view! {
                                                                    <div style="font-size: 10.5px; color: #7c93ad; margin-top: 4px; font-variant-numeric: tabular-nums;">{time_txt}</div>
                                                                })}
                                                            </div>
                                                            <button
                                                                type="button"
                                                                title="删除会话"
                                                                on:click=move |ev| {
                                                                    ev.stop_propagation();
                                                                    let target = sid_del.clone();
                                                                    spawn_local(async move {
                                                                        if crate::api::client::delete_session(&target).await.is_ok() {
                                                                            if active_session_id.get_untracked() == target {
                                                                                start_new_chat();
                                                                            } else {
                                                                                set_sessions_refresh.update(|n| *n += 1);
                                                                            }
                                                                        }
                                                                    });
                                                                }
                                                                style="border: none; background: transparent; color: #94a3b8; font-size: 14px; line-height: 1; padding: 0 2px; cursor: pointer; flex-shrink: 0;"
                                                            >
                                                                "×"
                                                            </button>
                                                        </div>
                                                    }
                                                }).collect_view()
                                            }}
                                        </>
                                    }.into_view()
                                }
                            }
                        }}
                    </div>
                </aside>
                <div class="agent-main" style="min-width: 0;">
                    <div class="chat-history" id="chat-scroller" node_ref=chat_history_ref>
                        <For
                            each=move || messages.get()
                            key=|m| m.0
                            children=move |(msg_id, sender, content_sig)| {
                                let class = if sender == "ai" { "chat-bubble bubble-ai" } else { "chat-bubble bubble-user" };
                                let is_ai = sender == "ai";

                                // [P1 优化] 缓存渲染结果
                                // 流式回答期间同一帧可能多次访问 inner_html，create_memo
                                // 保证 content_sig 不变时只渲染一次（pulldown-cmark 解析 + 白名单过滤）
                                let html_memo = create_memo(move |_| {
                                    crate::utils::sanitize::sanitize_html(&render_markdown(&content_sig.get()))
                                });

                                view! {
                                    // 流式首字到达前隐藏空 AI 占位气泡，避免与底部加载气泡同时出现“双气泡”
                                    <div
                                        class=class
                                        style=move || if is_ai && content_sig.get().trim().is_empty() { "display: none;" } else { "" }
                                    >
                                        {move || {
                                            if !is_ai {
                                                return None;
                                            }
                                            let steps = message_steps.get().get(&msg_id).cloned().unwrap_or_default();
                                            if steps.is_empty() {
                                                return None;
                                            }
                                            let count = steps.len();
                                            Some(view! {
                                                <details style="margin-bottom: 10px; padding: 6px 10px; border-radius: 8px; background: rgba(64, 158, 255, 0.08); border: 1px solid rgba(64, 158, 255, 0.18); font-size: 0.82em; color: #8c9db5;">
                                                    <summary style="cursor: pointer; user-select: none; color: #69b1ff; font-weight: 500;">
                                                        {format!("已完成 {} 步核查处理流程", count)}
                                                    </summary>
                                                    <div style="margin-top: 6px; display: flex; flex-direction: column; gap: 4px; padding-left: 4px;">
                                                        {steps.into_iter().map(|st| view! {
                                                            <div style="display: flex; align-items: center; gap: 6px;">
                                                                <span style="color: #52c41a; font-weight: 700;">"✓"</span>
                                                                <span>{st}</span>
                                                            </div>
                                                        }).collect_view()}
                                                    </div>
                                                </details>
                                            })
                                        }}
                                        <div
                                            class="chat-content markdown-content"
                                            // [P0 修复 XSS] 对 AI 返回的 markdown 渲染结果进行 HTML 白名单过滤
                                            // 防止恶意 <script>/on* 事件处理器注入执行
                                            inner_html=move || html_memo.get()
                                            on:click=move |ev: web_sys::MouseEvent| {
                                                use wasm_bindgen::JsCast;
                                                if let Some(target) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                                                    if let Ok(Some(anchor_el)) = target.closest("a") {
                                                        if let Some(href) = anchor_el.get_attribute("href") {
                                                            if let Some(idx) = href.find("#cite:") {
                                                                ev.prevent_default();
                                                                ev.stop_propagation();
                                                                let cid = href[idx + "#cite:".len()..].trim().to_string();
                                                                if !cid.is_empty() {
                                                                    open_citation(cid);
                                                                }
                                                            } else if href.contains("/knowledge-base/files/") {
                                                                ev.prevent_default();
                                                                ev.stop_propagation();
                                                                if let Some(win) = web_sys::window() {
                                                                    let _ = win.open_with_url_and_target(&href, "_blank");
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        ></div>
                                        {move || {
                                            message_timestamps.get().get(&msg_id).cloned().map(|ts| view! {
                                                <div style=if is_ai {
                                                    "margin-top: 8px; font-size: 0.74em; color: #6c7f99; text-align: left; user-select: none;"
                                                } else {
                                                    "margin-top: 6px; font-size: 0.74em; color: rgba(255, 255, 255, 0.55); text-align: right; user-select: none;"
                                                }>
                                                    {ts}
                                                </div>
                                            })
                                        }}
                                    </div>
                                }
                            }
                        />

                        // [V4.5.9] 全局式加载指示器：实时步骤时间线，确保永远处于消息列表最底部
                        {move || loading.get().then(|| view! {
                            <div class="chat-bubble bubble-ai" style="margin-bottom: 24px; width: fit-content; max-width: 78%;">
                                <div class="loading-steps-timeline" style="display: flex; flex-direction: column; gap: 6px;">
                                    {move || {
                                        let steps = process_steps.get();
                                        let items = if steps.is_empty() {
                                            let st = current_status.get();
                                            if st.trim().is_empty() || st == "系统待命中" {
                                                vec!["引擎正在深度审计中...".to_string()]
                                            } else {
                                                vec![st]
                                            }
                                        } else {
                                            steps
                                        };
                                        let total = items.len();
                                        items.into_iter().enumerate().map(|(idx, step_text)| {
                                            let is_last = idx + 1 == total;
                                            if is_last {
                                                view! {
                                                    <div class="loading-content-placeholder" style="display: flex; align-items: center; gap: 8px;">
                                                        <span class="typing-text" style="font-size: 0.85em; opacity: 0.85; color: #409eff; font-weight: 600;">
                                                            {step_text}
                                                        </span>
                                                        <div class="dot-jump">
                                                            <span class="typing-dot" style="background: #409eff"></span>
                                                            <span class="typing-dot" style="background: #409eff; animation-delay: 0.2s"></span>
                                                            <span class="typing-dot" style="background: #409eff; animation-delay: 0.4s"></span>
                                                        </div>
                                                    </div>
                                                }.into_view()
                                            } else {
                                                view! {
                                                    <div style="display: flex; align-items: center; gap: 6px; font-size: 0.8em; opacity: 0.65; color: #8c9db5;">
                                                        <span style="color: #52c41a; font-weight: 700;">"✓"</span>
                                                        <span>{step_text}</span>
                                                    </div>
                                                }.into_view()
                                            }
                                        }).collect_view()
                                    }}
                                </div>
                            </div>
                        })}
                    </div>

                    <div class="chat-input-area">
                        <div class="chat-quick-bar">
                            {QUICK_PROMPTS.iter().map(|&(label, prompt)| {
                                view! {
                                    <button
                                        type="button"
                                        class="quick-prompt-btn"
                                        on:click=move |_| set_input_val.set(prompt.to_string())
                                    >
                                        {label}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <form 
                            class="chat-input-wrapper"
                            on:submit={
                                let send = on_submit_send.clone();
                                move |ev| {
                                    ev.prevent_default();
                                    send();
                                }
                            }
                        >
                            <input 
                                type="text" 
                                placeholder="输入您的问题，例如：‘总结本月高风险案例’" 
                                prop:value=input_val
                                on:input=move |e| set_input_val.set(event_target_value(&e))
                            />
                            <button 
                                type="submit"
                                class="btn btn-primary" 
                                style="background: #1890ff; border-color: #1890ff; border-radius: 20px; padding: 0 24px;"
                            >
                                {move || {
                                    let q_len = pending_queue.get().len();
                                    if q_len > 0 { format!("排队中 ({})", q_len) }
                                    else if loading.get() { "处理中...".to_string() }
                                    else { "发送".to_string() }
                                }}
                            </button>
                        </form>
                    </div>
                </div>

                {move || show_side_panel.get().then(|| view! {
                    <aside class="agent-side">
                        <div class="context-task">
                            <h4>"当前关注任务"</h4>
                            <div style="margin-bottom: 8px; opacity: 0.9;">"编号: TEST-PUN-001"</div>
                            <div style="font-weight: 600; font-size: 14px; margin-bottom: 12px;">"长沙第一医院违规报销案"</div>
                            <div style="font-size: 12px; line-height: 1.5; color: rgba(255,255,255,0.7);">
                                "当前进度：立案待审批。系统已自动关联《医疗保障基金使用监督管理条例》第十五条。"
                            </div>
                        </div>

                        <div class="quick-action-card">
                            <div class="action-title">"智能辅助工具"</div>
                            <div class="action-chips">
                                {QUICK_PROMPTS.iter().map(|&(label, prompt)| {
                                    view! {
                                        <span
                                            class="chip"
                                            on:click=move |_| set_input_val.set(prompt.to_string())
                                        >
                                            {label}
                                        </span>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        <div class="quick-action-card">
                            <div class="action-title">"知识库搜索"</div>
                            <div class="action-chips">
                                <span
                                    class="chip"
                                    style="background: rgba(16,185,129,0.12); border-color: rgba(16,185,129,0.4); color: #34d399;"
                                    on:click=move |_| set_input_val.set("请检索最新医保基金监管相关政策法规条款。".to_string())
                                >
                                    "最新监管政策"
                                </span>
                                <span
                                    class="chip"
                                    style="background: rgba(245,158,11,0.12); border-color: rgba(245,158,11,0.4); color: #fbbf24;"
                                    on:click=move |_| set_input_val.set("请查询地方医保行政处罚裁量基准。".to_string())
                                >
                                    "地方裁量基准"
                                </span>
                            </div>
                        </div>
                    </aside>
                })}
            </div>

            // --- [V4.2 Intervention HUB] ---
            {move || selected_checkpoint.get().map(|(id, version): (String, String)| view! {
                <div class="intervention-overlay" style="position: fixed; inset: 0; background: rgba(0,0,0,0.6); display: flex; justify-content: center; align-items: center; z-index: 20000; backdrop-filter: blur(4px);">
                    <div class="intervention-card" style="background: #fff; width: 500px; border-radius: 12px; overflow: hidden; box-shadow: 0 10px 40px rgba(0,0,0,0.3);">
                        <div style="background: #1e293b; color: white; padding: 16px 20px; display: flex; justify-content: space-between; align-items: center;">
                            <h3 style="margin: 0; font-size: 16px;">"时空干预面板 (Intervention HUB)"</h3>
                            <button on:click=move |_| set_selected_checkpoint.set(None) style="background: transparent; border: none; color: white; cursor: pointer;">"✕"</button>
                        </div>
                        
                        <div style="padding: 20px;">
                            <div style="font-size: 12px; color: #64748b; margin-bottom: 12px;">
                                "Checkpoint ID: " <code style="background: #f1f5f9; padding: 2px 4px; border-radius: 4px;">{id.clone()}</code>
                                <span style="margin-left: 12px;">"版本: " {version}</span>
                            </div>

                            <div style="margin-bottom: 16px;">
                                <label style="display: block; font-size: 14px; font-weight: 600; margin-bottom: 8px;">"人工注入/修正线索 (Findings Override)"</label>
                                <textarea 
                                    style="width: 100%; height: 120px; border: 1px solid #dcdfe6; border-radius: 8px; padding: 12px; font-size: 13px; font-family: inherit; resize: none;"
                                    placeholder="输入修正后的业务事实，AI 将根据此事实重新推演..."
                                    on:input=move |e| set_intervention_input.set(event_target_value(&e))
                                    prop:value=intervention_input
                                />
                            </div>

                            <div style="display: flex; gap: 12px;">
                                <button 
                                    class="btn" 
                                    style="flex: 1; background: #60a5fa; color: white;"
                                    on:click=move |_| {
                                        let input = intervention_input.get();
                                        spawn_local(async move {
                                            let _ = crate::api::client::update_state(&input).await;
                                            set_selected_checkpoint.set(None);
                                            // TODO: 触发自动重启
                                        });
                                    }
                                >
                                    "注入修正并继续"
                                </button>
                                <button 
                                    class="btn" 
                                    style="flex: 1; background: #f1f5f9; color: #1e293b;"
                                    on:click=move |_| set_selected_checkpoint.set(None)
                                >
                                    "取消"
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            })}

            // --- [V4.5 Token Switch Modal] ---
            {move || token_error_suggest.get().map(|suggestion| view! {
                <div class="token-modal-overlay" style="position: fixed; inset: 0; background: rgba(0,0,0,0.7); display: flex; justify-content: center; align-items: center; z-index: 30000; backdrop-filter: blur(8px);">
                    <div style="background: #fff; width: 420px; border-radius: 16px; padding: 32px; text-align: center; box-shadow: 0 20px 50px rgba(0,0,0,0.5);">
                        <div style="width: 64px; height: 64px; background: #fff7e6; color: #faad14; border-radius: 50%; display: flex; align-items: center; justify-content: center; margin: 0 auto 20px; font-size: 32px;">"!"</div>
                        <h3 style="margin-bottom: 12px; font-weight: 700;">"当前模型额度已满"</h3>
                        <p style="color: #64748b; font-size: 14px; line-height: 1.6; margin-bottom: 24px;">"您的当前选中的模型由于由于额度受限制已暂停服务。为了保证您的审计工作不被中断，建议一键切换到可用的算力方案。"</p>
                        
                        <div style="background: #f8fafc; border-radius: 8px; padding: 16px; margin-bottom: 24px; border: 1px dashed #cbd5e1;">
                            <span style="font-size: 12px; color: #94a3b8; display: block; margin-bottom: 4px;">"建议切换至"</span>
                            <span style="font-weight: 700; color: #1e293b; font-size: 16px;">{suggestion.clone()}</span>
                        </div>

                        <div style="display: flex; flex-direction: column; gap: 12px;">
                            <button 
                                style="background: #2563eb; color: white; border: none; padding: 12px; border-radius: 8px; font-weight: 600; cursor: pointer;"
                                on:click={
                                    let send = on_token_modal_send.clone();
                                    let sugg = suggestion.clone();
                                    move |_| {
                                        if sugg != "None" {
                                            set_selected_model.set(Some(sugg.clone()));
                                            set_token_error_suggest.set(None);
                                            // 触发重新发送逻辑
                                            send();
                                        } else {
                                            set_token_error_suggest.set(None);
                                        }
                                    }
                                }
                            >
                                "立即切换并继续推理"
                            </button>
                            <button 
                                style="background: #f1f5f9; color: #475569; border: none; padding: 12px; border-radius: 8px; font-weight: 500; cursor: pointer;"
                                on:click=move |_| set_token_error_suggest.set(None)
                            >
                                "稍后处理"
                            </button>
                        </div>
                    </div>
                </div>
            })}

            // --- [V228.0 原文溯源预览抽屉] ---
            {move || citation_drawer_open.get().then(|| view! {
                <div
                    class="citation-drawer-overlay"
                    on:click=move |_| set_citation_drawer_open.set(false)
                    style="position: fixed; inset: 0; background: rgba(15, 23, 42, 0.45); display: flex; justify-content: flex-end; z-index: 25000; backdrop-filter: blur(2px);"
                >
                    <div
                        on:click=move |ev: web_sys::MouseEvent| ev.stop_propagation()
                        style="width: 460px; max-width: 92vw; height: 100%; background: #ffffff; box-shadow: -8px 0 32px rgba(15,23,42,0.18); display: flex; flex-direction: column; overflow: hidden;"
                    >
                        <div style="padding: 18px 20px; background: #0f172a; color: #f8fafc; display: flex; align-items: center; justify-content: space-between;">
                            <div>
                                <div style="font-size: 15px; font-weight: 700;">"引文原文溯源核验"</div>
                                <div style="font-size: 11px; color: #94a3b8; margin-top: 2px;">"点击报告引文角标调取原始依据"</div>
                            </div>
                            <button
                                type="button"
                                on:click=move |_| set_citation_drawer_open.set(false)
                                style="background: transparent; border: none; color: #cbd5e1; font-size: 18px; cursor: pointer; padding: 4px 8px;"
                            >
                                "×"
                            </button>
                        </div>
                        <div style="flex: 1; overflow-y: auto; padding: 20px;">
                            {move || {
                                if citation_loading.get() {
                                    view! {
                                        <div style="padding: 40px 0; text-align: center; color: #64748b; font-size: 13px;">"正在调取原文档与引文片段..."</div>
                                    }.into_view()
                                } else {
                                    match active_citation.get() {
                                        Some(Ok(detail)) => {
                                            let source_label = match detail.source_type.as_str() {
                                                "law_rag" => "国家医保法规原文库",
                                                "vector_rag" => "业务知识文档库",
                                                "policy_registry" => "国家医保监管政策库",
                                                _ => "监管依据库",
                                            };
                                            let title_text = if !detail.law_title.is_empty() {
                                                detail.law_title.clone()
                                            } else if detail.source_doc.starts_with("configs/") || detail.source_doc.ends_with(".yaml") {
                                                "医保监管政策规则库".to_string()
                                            } else {
                                                detail.source_doc.clone()
                                            };
                                            let page_badge = detail.page_num.map(|p| format!("第{}页", p)).unwrap_or_default();
                                            let loc_parts: Vec<String> = [
                                                detail.article_num.clone(),
                                                page_badge,
                                                detail.section_path.clone(),
                                            ].into_iter().filter(|s| !s.is_empty()).collect();
                                            let loc_text = if loc_parts.is_empty() { "主文条款".to_string() } else { loc_parts.join(" · ") };
                                            let snippet_text = if detail.snippet.trim().is_empty() {
                                                "（该规则条目未附带原文摘录，请结合条款编号核对）".to_string()
                                            } else {
                                                detail.snippet.clone()
                                            };
                                            view! {
                                                <div style="display: flex; flex-direction: column; gap: 14px;">
                                                    <div style="display: flex; align-items: center; gap: 8px; flex-wrap: wrap;">
                                                        <span style="background: #eff6ff; color: #1d4ed8; border: 1px solid #bfdbfe; font-size: 11px; font-weight: 600; padding: 2px 8px; border-radius: 999px;">{source_label}</span>
                                                        <code style="background: #f1f5f9; color: #334155; font-size: 11px; padding: 2px 6px; border-radius: 4px;">{detail.citation_id.clone()}</code>
                                                    </div>
                                                    <div>
                                                        <div style="font-size: 16px; font-weight: 700; color: #0f172a; line-height: 1.4;">{title_text}</div>
                                                        <div style="font-size: 12px; color: #64748b; margin-top: 4px;">{loc_text}</div>
                                                    </div>
                                                    <div style="background: #f8fafc; border-left: 4px solid #2563eb; border-radius: 6px; padding: 14px; font-size: 13px; color: #1e293b; line-height: 1.7; white-space: pre-wrap;">
                                                        {snippet_text}
                                                    </div>
                                                    {detail.file_url.clone().map(|url| {
                                                        let btn_label = match detail.page_num {
                                                            Some(p) => format!("📄 打开原文档精准定位（第 {} 页）↗", p),
                                                            None => "📄 打开知识库原文档 ↗".to_string(),
                                                        };
                                                        view! {
                                                            <a
                                                                href=url
                                                                target="_blank"
                                                                rel="external noopener noreferrer"
                                                                style="display: inline-flex; align-items: center; justify-content: center; gap: 6px; padding: 10px 14px; background: #2563eb; color: #ffffff; border-radius: 8px; font-size: 13px; font-weight: 600; text-decoration: none;"
                                                            >
                                                                {btn_label}
                                                            </a>
                                                        }
                                                    })}
                                                    {detail.page_context.map(|ctx| view! {
                                                        <div style="border: 1px solid #e2e8f0; border-radius: 8px; padding: 12px; background: #fff;">
                                                            <div style="font-size: 12px; font-weight: 600; color: #475569; margin-bottom: 6px;">"原文档当页上下文"</div>
                                                            <div style="font-size: 12px; color: #334155; line-height: 1.6; white-space: pre-wrap; max-height: 220px; overflow-y: auto;">{ctx}</div>
                                                        </div>
                                                    })}
                                                    <div style="margin-top: 4px; padding: 10px 12px; background: #f0fdf4; border: 1px solid #bbf7d0; border-radius: 8px; font-size: 12px; color: #166534;">
                                                        "✓ 原文内容哈希已核验：" <code>{detail.content_hash}</code>
                                                    </div>
                                                </div>
                                            }.into_view()
                                        }
                                        Some(Err(err)) => view! {
                                            <div style="padding: 20px; background: #fef2f2; border: 1px solid #fecaca; border-radius: 8px; color: #991b1b; font-size: 13px;">
                                                {"未能调取该引文记录："}{err}
                                            </div>
                                        }.into_view(),
                                        None => view! { <div></div> }.into_view(),
                                    }
                                }
                            }}
                        </div>
                    </div>
                </div>
            })}
        </div>
    }
}
