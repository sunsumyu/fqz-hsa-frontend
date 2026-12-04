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

#[component]
pub fn AgentPage() -> impl IntoView {
    let (disable_security_mask, set_disable_security_mask) = use_context::<(ReadSignal<bool>, WriteSignal<bool>)>()
        .expect("Security mask context must be provided");

    // 注意：body 的 no-security-mask 类切换已移至 App 组件（V182.0）
    // 此处仅消费信号，不再重复操作 body class

    let (active_session_id, set_active_session_id) = create_signal(crate::api::client::get_or_create_session_id());
    let session_display = move || {
        let s = active_session_id.get();
        if s.len() > 8 {
            format!("...{}", &s[s.len() - 8..])
        } else {
            s
        }
    };
    let (sessions_refresh, set_sessions_refresh) = create_signal(0usize);

    let (input_val, set_input_val) = create_signal(String::new());
    let msg_id_counter = create_rw_signal(0usize);
    
    // [V4.2.5] 升级为 RwSignal 以强制触发 UI 响应，特别针对 Edge 浏览器渲染优化
    let messages = create_rw_signal(vec![
        (0usize, "ai".to_string(), create_rw_signal("你好！我是您的智能稽核助手。我可以帮您分析医疗数据、识别潜在欺诈风险，或者为您起草稽核报告。".to_string())),
    ]);
    
    let (loading, set_loading) = create_signal(false);
    
    // [V4.5.8] 消息排队系统：支持在回答时连续输入
    let (pending_queue, set_pending_queue) = create_signal(VecDeque::<String>::new());
    
    // 强制清理缓存标志：启动日志
    create_effect(move |_| {
        logging::log!(">>> [SYSTEM] 智能稽核 WASM V4.2.5 (加固版) 载入成功");
    });
    
    // 模型选择状态
    let (selected_model, set_selected_model) = create_signal(None::<String>);
    // 实时运行中的引擎身份 [V4.5.4] 强制初始化为非 None 字符以示正在链接
    let (active_engine, set_active_engine) = create_signal(String::from("算力并网中..."));
    // [V15.5] 实时业务逻辑状态显示
    let (current_status, set_current_status) = create_signal(String::from("系统待命中"));
    
    // [V35.0] 实时算力治理统计 (HUD)
    let (total_tokens, set_total_tokens) = create_signal(0usize);
    let (total_cost, set_total_cost) = create_signal(0.0f64);
    let (current_role, set_current_role) = create_signal(String::from("IDLE"));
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
        if loading.get_untracked() {
            return;
        }
        logging::log!(">>> [UI] 创建新对话会话...");
        let new_id = crate::api::client::reset_session_id();
        set_active_session_id.set(new_id);
        messages.set(vec![
            (0usize, "ai".to_string(), create_rw_signal("你好！我是您的智能稽核助手。我可以帮您分析医疗数据、识别潜在欺诈风险，或者为您起草稽核报告。".to_string())),
        ]);
        msg_id_counter.set(1);
        set_total_tokens.set(0);
        set_total_cost.set(0.0);
        set_current_role.set("IDLE".to_string());
        set_current_status.set("系统待命中".to_string());
        set_pending_queue.set(VecDeque::new());
        set_sessions_refresh.update(|n| *n += 1);
    };

    let switch_session = move |sid: String| {
        if loading.get_untracked() || sid == active_session_id.get_untracked() {
            return;
        }
        crate::api::client::set_session_id(&sid);
        set_active_session_id.set(sid.clone());
        set_total_tokens.set(0);
        set_total_cost.set(0.0);
        set_current_role.set("IDLE".to_string());
        set_current_status.set("正在加载历史对话...".to_string());
        spawn_local(async move {
            let res = crate::api::client::get_session_messages(&sid).await;
            if active_session_id.get_untracked() != sid {
                return;
            }
            match res {
                Ok(history) if !history.is_empty() => {
                    let msgs = history
                        .into_iter()
                        .enumerate()
                        .map(|(i, m)| (i + 1, m.role, create_rw_signal(m.content)))
                        .collect::<Vec<_>>();
                    let next_counter = msgs.len() + 1;
                    messages.set(msgs);
                    msg_id_counter.set(next_counter);
                    request_animation_frame(move || scroll_to_bottom());
                }
                _ => {
                    messages.set(vec![
                        (0usize, "ai".to_string(), create_rw_signal("你好！我是您的智能稽核助手。我可以帮您分析医疗数据、识别潜在欺诈风险，或者为您起草稽核报告。".to_string())),
                    ]);
                    msg_id_counter.set(1);
                }
            }
            set_current_status.set("系统待命中".to_string());
        });
    };

    // 当历史记录加载完成时，同步到 messages 信号
    create_effect(move |_| {
        if let Some(Ok(history)) = history_res.get() {
            if !history.is_empty() {
                // 仅在当前处于初始状态（未发送新提问）时同步历史，防止覆盖正在进行的实时对话
                let should_sync = messages.with_untracked(|m| m.len() <= 1);
                if should_sync {
                    let msgs = history.into_iter()
                        .enumerate()
                        .map(|(i, m)| {
                            // [V15.6] 角色归一化：由于后端 API 已收敛 role，这里仅做格式适配
                            (i + 1, m.role, create_rw_signal(m.content))
                        }).collect::<Vec<_>>();
                    
                    let next_counter = msgs.len() + 1;
                    messages.set(msgs);
                    msg_id_counter.set(next_counter);
                    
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
            set_loading.set(true);
            set_current_status.set(String::from("正在分析审计诉求..."));

            let user_id = msg_id_counter.get_untracked() + 1;
            let ai_id = user_id + 1;
            msg_id_counter.set(ai_id);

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

            spawn_local(async move {
                use futures::StreamExt;
                let model_id_snapshot = selected_model.get_untracked();

                match crate::api::client::post_chat_stream(&msg_static, model_id_snapshot).await {
                    Ok(mut stream) => {
                        let mut decoder = ProtocolDecoder::new();

                        while let Some(chunk_result) = stream.next().await {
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
                                        AgentEvent::EngineIdent(engine_id) => {
                                            set_active_engine.set(engine_id);
                                        }
                                        AgentEvent::StatusUpdate(status_text) => {
                                            set_current_status.set(status_text);
                                        }
                                        AgentEvent::OutOfToken(suggestion) => {
                                            set_token_error_suggest.set(Some(suggestion));
                                        }
                                        AgentEvent::ResourceMetric { cost, role, tokens } => {
                                            set_total_cost.update(|c| *c += cost);
                                            set_current_role.set(role);
                                            set_total_tokens.update(|t| *t += tokens);
                                        }
                                        AgentEvent::PalacePacket(packet) => {
                                            process_palace_packet(&packet);
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        }

                        if let Some(AgentEvent::TextChunk(tail)) = decoder.flush() {
                            ai_sig.update(|s| s.push_str(&tail));
                            request_animation_frame(move || scroll_to_bottom());
                        }
                    }
                    Err(e) => {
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

    view! {
        <div class="page-container" style="background: #f0f2f5; padding: 24px; height: 100%; display: flex; flex-direction: column; box-sizing: border-box; overflow: hidden;">
            <header class="page-header" style="background: transparent; border: none; padding: 0 0 16px 0; display: flex; flex-wrap: wrap; align-items: center; gap: 12px 24px;">
                // [V36.0] 标题组：整组禁断行、禁压缩，防止"智能稽核助/手"、"新对/话"式挤压换行
                <h2 style="font-size: 24px; font-weight: 700; color: #1a1a1a; display: flex; align-items: center; gap: 16px; margin: 0; white-space: nowrap; flex-shrink: 0;">
                    "智能稽核助手"
                    <button 
                        type="button"
                        on:click=move |_| start_new_chat()
                        style="background: #409eff; color: white; border: none; padding: 4px 12px; border-radius: 6px; font-size: 13px; font-weight: 600; cursor: pointer; display: flex; align-items: center; gap: 4px; transition: all 0.2s; box-shadow: 0 2px 8px rgba(64,158,255,0.3); white-space: nowrap; flex-shrink: 0;"
                        on:mouse_over=move |e| { let _ = event_target::<web_sys::HtmlElement>(&e).style().set_property("background", "#66b1ff"); }
                        on:mouse_out=move |e| { let _ = event_target::<web_sys::HtmlElement>(&e).style().set_property("background", "#409eff"); }
                    >
                        <i class="el-icon-plus"></i> "新对话"
                    </button>
                    <span style="font-size: 14px; font-weight: 400; color: #67c23a; vertical-align: middle; white-space: nowrap; flex-shrink: 0;">
                        <span class="typing-dot"></span> " AI 在线预览"
                    </span>
                    <span style="font-size: 11px; font-weight: 400; color: #909399; margin-left: 8px; font-family: monospace; background: #eef1f6; padding: 2px 6px; border-radius: 4px; white-space: nowrap; flex-shrink: 0;">
                        "SSE_ID: " {session_display}
                    </span>
                </h2>
                
                // [V36.0] 算力控制组：整组禁压缩，胶囊文字禁断行
                <div style="display: flex; align-items: center; gap: 12px; flex-wrap: nowrap; flex-shrink: 0;">
                    // 模型选择下拉框
                    <div class="model-selector" style="background: rgba(255,255,255,0.8); padding: 4px 12px; border-radius: 20px; border: 1px solid #dcdfe6; display: flex; align-items: center; gap: 8px; flex-shrink: 0;">
                        <span style="font-size: 13px; color: #909399; white-space: nowrap;">"算力模型:"</span>
                        <select 
                            style="border: none; background: transparent; font-size: 13px; color: #303133; font-weight: 600; cursor: pointer; outline: none; white-space: nowrap;"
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
                                                    style=move || if is_disabled { "color: #c0c4cc;" } else { "" }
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

                    // 实时算力状态指示灯
                    <div style="font-size: 13px; color: #67c23a; background: rgba(103,194,58,0.1); padding: 4px 12px; border-radius: 20px; border: 1px solid rgba(103,194,58,0.2); display: flex; align-items: center; gap: 6px; white-space: nowrap; flex-shrink: 0;">
                        <span class="typing-dot" style="background: #67c23a; width: 6px; height: 6px; box-shadow: 0 0 8px #67c23a;"></span>
                        <span style="font-weight: 500;">{move || active_engine.get()}</span>
                    </div>

                    // [V15.5] 业务状态指示器 (业务视角)
                    <div style="font-size: 13px; color: #409eff; background: rgba(64,158,255,0.1); padding: 4px 12px; border-radius: 20px; border: 1px solid rgba(64,158,255,0.2); display: flex; align-items: center; gap: 6px; white-space: nowrap; flex-shrink: 0;">
                        <i class="el-icon-loading" style="font-size: 14px;"></i>
                        <span style="font-weight: 600;">{move || current_status.get()}</span>
                    </div>

                    </div>

                // [V36.0] 实时算力治理 HUD：整组禁内部换行，放不下时整组落到下一行并右对齐
                <div class="governance-hud" style="display: flex; gap: 12px; margin-left: auto; flex-wrap: nowrap;">
                    <div class="hud-item" style="background: rgba(30,41,59,0.9); backdrop-filter: blur(8px); border: 1px solid rgba(255,255,255,0.1); padding: 10px 16px; border-radius: 12px; min-width: 130px; box-shadow: 0 4px 12px rgba(0,0,0,0.1); flex-shrink: 0;">
                        <div style="font-size: 11px; color: #94a3b8; text-transform: uppercase; letter-spacing: 0.05em; margin-bottom: 4px;">"当前链路角色"</div>
                        <div style="font-size: 16px; font-weight: 700; color: #38bdf8; font-family: monospace;">{move || current_role.get()}</div>
                    </div>
                    <div class="hud-item" style="background: rgba(30,41,59,0.9); backdrop-filter: blur(8px); border: 1px solid rgba(255,255,255,0.1); padding: 10px 16px; border-radius: 12px; min-width: 130px; box-shadow: 0 4px 12px rgba(0,0,0,0.1); flex-shrink: 0;">
                        <div style="font-size: 11px; color: #94a3b8; text-transform: uppercase; letter-spacing: 0.05em; margin-bottom: 4px;">"累计 Token 消耗"</div>
                        <div style="font-size: 16px; font-weight: 700; color: #facc15;">{move || total_tokens.get()}</div>
                    </div>
                    <div class="hud-item" style="background: rgba(30,41,59,0.9); backdrop-filter: blur(8px); border: 1px solid rgba(255,255,255,0.1); padding: 10px 16px; border-radius: 12px; min-width: 130px; box-shadow: 0 4px 12px rgba(0,0,0,0.1); flex-shrink: 0;">
                        <div style="font-size: 11px; color: #94a3b8; text-transform: uppercase; letter-spacing: 0.05em; margin-bottom: 4px;">"当前会话预估成本"</div>
                        <div style="font-size: 16px; font-weight: 700; color: #fb7185;">"¥" {move || format!("{:.4}", total_cost.get())}</div>
                    </div>
                </div>
            </header>

            <div class="agent-container" style="flex: 1; min-height: 0; height: auto;">
                <aside class="agent-history-side" style="width: 240px; flex-shrink: 0; background: #ffffff; border-radius: 12px; border: 1px solid #e5e9f2; box-shadow: 0 2px 12px rgba(0,0,0,0.05); display: flex; flex-direction: column; overflow: hidden; z-index: 1; position: relative;">
                    <div style="padding: 12px 14px; border-bottom: 1px solid #f1f5f9; display: flex; align-items: center; justify-content: space-between;">
                        <span style="font-size: 14px; font-weight: 700; color: #1e293b;">"历史对话"</span>
                        <button
                            type="button"
                            on:click=move |_| set_sessions_refresh.update(|n| *n += 1)
                            style="border: 1px solid #e2e8f0; background: #f8fafc; color: #475569; font-size: 11px; padding: 2px 8px; border-radius: 6px; cursor: pointer;"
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
                                                <div style="padding: 10px 12px; border-radius: 8px; background: #eff6ff; border: 1px solid #bfdbfe;">
                                                    <div style="font-size: 13px; font-weight: 600; color: #1d4ed8; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">"新对话（当前草稿）"</div>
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
                                                    let item_style = if is_active {
                                                        "padding: 10px 12px; border-radius: 8px; background: #eff6ff; border: 1px solid #bfdbfe; cursor: pointer; display: flex; align-items: flex-start; justify-content: space-between; gap: 6px;"
                                                    } else {
                                                        "padding: 10px 12px; border-radius: 8px; background: #f8fafc; border: 1px solid transparent; cursor: pointer; display: flex; align-items: flex-start; justify-content: space-between; gap: 6px;"
                                                    };
                                                    view! {
                                                        <div style=item_style on:click=move |_| switch_session(sid_click.clone())>
                                                            <div style="min-width: 0; flex: 1;">
                                                                <div style="font-size: 13px; font-weight: 600; color: #1e293b; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">{title_txt}</div>
                                                                <div style="font-size: 11px; color: #64748b; margin-top: 3px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">{preview_txt}</div>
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
                            children=move |(_id, sender, content_sig)| {
                                let class = if sender == "ai" { "chat-bubble bubble-ai" } else { "chat-bubble bubble-user" };

                                // [P1 优化] 缓存渲染结果
                                // 流式回答期间同一帧可能多次访问 inner_html，create_memo
                                // 保证 content_sig 不变时只渲染一次（pulldown-cmark 解析 + 白名单过滤）
                                let html_memo = create_memo(move |_| {
                                    crate::utils::sanitize::sanitize_html(&render_markdown(&content_sig.get()))
                                });

                                view! {
                                    <div class=class>
                                        <div
                                            class="chat-content markdown-content"
                                            // [P0 修复 XSS] 对 AI 返回的 markdown 渲染结果进行 HTML 白名单过滤
                                            // 防止恶意 <script>/on* 事件处理器注入执行
                                            inner_html=move || html_memo.get()
                                        ></div>
                                    </div>
                                }
                            }
                        />

                        // [V4.5.9] 全局式加载指示器：确保永远处于消息列表最底部，且全局唯一
                        {move || loading.get().then(|| view! {
                            <div class="chat-bubble bubble-ai" style="margin-bottom: 24px; width: fit-content;">
                                <div class="loading-content-placeholder" style="display: flex; align-items: center; gap: 8px;">
                                    <span class="typing-text" style="font-size: 0.85em; opacity: 0.7; color: #409eff; font-weight: 600;">"引擎正在深度审计中..."</span>
                                    <div class="dot-jump">
                                        <span class="typing-dot" style="background: #409eff"></span>
                                        <span class="typing-dot" style="background: #409eff; animation-delay: 0.2s"></span>
                                        <span class="typing-dot" style="background: #409eff; animation-delay: 0.4s"></span>
                                    </div>
                                </div>
                            </div>
                        })}
                    </div>

                    <div class="chat-input-area">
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
                                style="border-radius: 20px; padding: 0 24px;"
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
                            <span class="chip">"风险点识别"</span>
                            <span class="chip">"同类案例比对"</span>
                            <span class="chip">"合规性初筛"</span>
                            <span class="chip">"生成笔录草稿"</span>
                        </div>
                    </div>

                    <div class="quick-action-card">
                        <div class="action-title">"知识库搜索"</div>
                        <div class="action-chips">
                            <span class="chip" style="background: #f6ffed; border-color: #b7eb8f; color: #52c41a;">"最新监管政策"</span>
                            <span class="chip" style="background: #fff7e6; border-color: #ffd591; color: #fa8c16;">"地方裁量基准"</span>
                        </div>
                    </div>
                </aside>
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
        </div>
    }
}
