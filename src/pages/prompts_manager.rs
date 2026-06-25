use leptos::*;
use leptos_router::A;
use crate::api::client::{
    get_prompts_list, get_prompt_details, get_prompt_history,
    save_prompt, rollback_prompt, compare_prompts,
    PromptDetail, PromptSaveRequest, PromptRollbackRequest
};

#[component]
pub fn PromptsManagerPage() -> impl IntoView {
    let (refresh_trigger, set_refresh_trigger) = create_signal(0);
    let (active_prompt_id, set_active_prompt_id) = create_signal(None::<String>);
    let (editor_content, set_editor_content) = create_signal(String::new());
    let (new_version, set_new_version) = create_signal(String::new());
    let (new_description, set_new_description) = create_signal(String::new());
    
    // Checklist checkbox selection for diff
    let (selected_diff_versions, set_selected_diff_versions) = create_signal(Vec::<String>::new());
    let (diff_modal_open, set_diff_modal_open) = create_signal(false);
    let (diff_data_state, set_diff_data_state) = create_signal(None::<crate::api::client::PromptCompareResponse>);
    
    // Toast notifications state
    let (toast_msg, set_toast_msg) = create_signal(None::<String>);
    let (toast_type, set_toast_type) = create_signal("success".to_string()); // "success" or "danger"

    let show_toast = move |msg: String, is_err: bool| {
        set_toast_msg.set(Some(msg));
        set_toast_type.set(if is_err { "danger".to_string() } else { "success".to_string() });
        // Auto dismiss after 3 seconds
        set_timeout(
            move || {
                set_toast_msg.set(None);
            },
            std::time::Duration::from_secs(3),
        );
    };

    // Prompts list resource
    let prompts_res = create_resource(
        move || refresh_trigger.get(),
        |_| async { get_prompts_list().await }
    );

    // Selected prompt details and history resources
    let details_res = create_resource(
        move || (active_prompt_id.get(), refresh_trigger.get()),
        |(prompt_id, _)| async move {
            if let Some(pid) = prompt_id {
                get_prompt_details(&pid).await
            } else {
                Err("No active prompt selected".to_string())
            }
        }
    );

    let history_res = create_resource(
        move || (active_prompt_id.get(), refresh_trigger.get()),
        |(prompt_id, _)| async move {
            if let Some(pid) = prompt_id {
                get_prompt_history(&pid).await
            } else {
                Err("No active prompt selected".to_string())
            }
        }
    );

    // Synchronize editor text & automatic version bump when prompt detail is loaded
    create_effect(move |_| {
        if let Some(Ok(res)) = details_res.get() {
            let detail = res.data;
            set_editor_content.set(detail.system_template.clone());
            
            // Auto version bump suggestion (e.g. 1.0.0 -> 1.0.1)
            let parts: Vec<&str> = detail.version.split('.').collect();
            if parts.len() == 3 {
                if let Ok(patch) = parts[2].parse::<u32>() {
                    set_new_version.set(format!("{}.{}.{}", parts[0], parts[1], patch + 1));
                } else {
                    set_new_version.set(format!("{}.1", detail.version));
                }
            } else {
                set_new_version.set(format!("{}.1", detail.version));
            }
            set_new_description.set(String::new());
            set_selected_diff_versions.set(Vec::new());
        }
    });

    let on_refresh_list = move |_| {
        set_refresh_trigger.update(|n| *n += 1);
        show_toast("刷新成功".to_string(), false);
    };

    let on_save = move |_| {
        let prompt_id = match active_prompt_id.get_untracked() {
            Some(pid) => pid,
            None => return
        };
        let version = new_version.get_untracked();
        let description = new_description.get_untracked();
        let system_template = editor_content.get_untracked();

        if version.trim().is_empty() {
            show_toast("❌ 版本号不能为空".to_string(), true);
            return;
        }

        spawn_local(async move {
            let req = PromptSaveRequest {
                prompt_id,
                version,
                description,
                system_template,
                variables: Vec::new(), // Backend parses/loads it automatically or inherits
                has_messages_placeholder: true,
                human_suffix: None,
            };
            match save_prompt(&req).await {
                Ok(res) => {
                    if res.ok {
                        show_toast(res.message, false);
                        set_refresh_trigger.update(|n| *n += 1);
                    } else {
                        show_toast("❌ 保存失败".to_string(), true);
                    }
                }
                Err(err) => {
                    show_toast(format!("❌ 连接失败: {}", err), true);
                }
            }
        });
    };

    let on_rollback = move |target_ver: String| {
        let prompt_id = match active_prompt_id.get_untracked() {
            Some(pid) => pid,
            None => return
        };
        
        spawn_local(async move {
            let req = PromptRollbackRequest {
                prompt_id,
                target_version: target_ver,
            };
            match rollback_prompt(&req).await {
                Ok(res) => {
                    if res.ok {
                        show_toast(res.message, false);
                        set_refresh_trigger.update(|n| *n += 1);
                    } else {
                        show_toast("❌ 回滚失败".to_string(), true);
                    }
                }
                Err(err) => {
                    show_toast(format!("❌ 连接失败: {}", err), true);
                }
            }
        });
    };

    let on_toggle_diff_checkbox = move |ver: String, is_checked: bool| {
        set_selected_diff_versions.update(|vers| {
            if is_checked {
                if !vers.contains(&ver) {
                    vers.push(ver);
                }
            } else {
                vers.retain(|v| v != &ver);
            }
        });
    };

    let on_compare = move |_| {
        let vers = selected_diff_versions.get_untracked();
        if vers.len() != 2 {
            show_toast("⚠️ 请选择恰好 2 个版本进行差异比对！".to_string(), true);
            return;
        }

        let prompt_id = match active_prompt_id.get_untracked() {
            Some(pid) => pid,
            None => return
        };

        let ver_a = vers[0].clone();
        let ver_b = vers[1].clone();

        spawn_local(async move {
            match compare_prompts(&prompt_id, &ver_a, &ver_b).await {
                Ok(res) => {
                    if res.ok {
                        set_diff_data_state.set(Some(res));
                        set_diff_modal_open.set(true);
                    } else {
                        show_toast("❌ 获取版本比对失败".to_string(), true);
                    }
                }
                Err(err) => {
                    show_toast(format!("❌ 比对失败: {}", err), true);
                }
            }
        });
    };

    view! {
        <div class="prompts-manager-container">
            <style>
                r#"
                .prompts-manager-container {
                    background: #020617;
                    color: #f8fafc;
                    min-height: 100vh;
                    display: flex;
                    flex-direction: column;
                    font-family: 'Outfit', sans-serif;
                    overflow: hidden;
                    margin: -24px; /* compensate for outer layout container padding */
                    height: 100vh;
                }
                .logo-header {
                    padding: 18px 30px;
                    border-bottom: 1px solid #334155;
                    background: #0f172a;
                    display: flex;
                    align-items: center;
                    justify-content: space-between;
                }
                .logo-title {
                    font-size: 1.3rem;
                    font-weight: 800;
                    background: linear-gradient(to right, #38bdf8, #818cf8);
                    -webkit-background-clip: text;
                    -webkit-text-fill-color: transparent;
                }
                .back-link {
                    color: #94a3b8;
                    text-decoration: none;
                    font-size: 0.85rem;
                    display: flex;
                    align-items: center;
                    gap: 6px;
                    transition: 0.2s;
                }
                .back-link:hover { color: #38bdf8; }
                .layout-workspace {
                    flex: 1;
                    display: flex;
                    overflow: hidden;
                }
                .left-pane {
                    width: 320px;
                    background: #0f172a;
                    border-right: 1px solid #334155;
                    overflow-y: auto;
                    display: flex;
                    flex-direction: column;
                    padding: 20px;
                    gap: 15px;
                    flex-shrink: 0;
                }
                .right-pane {
                    flex: 1;
                    display: flex;
                    flex-direction: column;
                    overflow: hidden;
                    background: radial-gradient(circle at 80% 20%, rgba(56, 189, 248, 0.05), transparent 40%);
                }
                .prompt-card {
                    background: rgba(15, 23, 42, 0.85);
                    border: 1px solid #334155;
                    border-radius: 12px;
                    padding: 20px;
                    cursor: pointer;
                    transition: 0.3s;
                }
                .prompt-card:hover {
                    transform: translateY(-2px);
                    border-color: #38bdf8;
                    box-shadow: 0 4px 20px -5px rgba(56, 189, 248, 0.2);
                }
                .prompt-card.active {
                    border-color: #818cf8;
                    background: rgba(129, 140, 248, 0.1);
                }
                .prompt-card h3 {
                    margin: 0 0 10px 0;
                    font-size: 1.1rem;
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                }
                .prompt-version-tag {
                    font-size: 0.75rem;
                    background: rgba(56, 189, 248, 0.2);
                    color: #38bdf8;
                    padding: 2px 8px;
                    border-radius: 20px;
                    border: 1px solid rgba(56, 189, 248, 0.3);
                    font-weight: 600;
                }
                .prompt-card p {
                    margin: 0;
                    font-size: 0.85rem;
                    color: #94a3b8;
                    line-height: 1.4;
                    display: -webkit-box;
                    -webkit-line-clamp: 2;
                    -webkit-box-orient: vertical;
                    overflow: hidden;
                }
                .prompt-card-footer {
                    margin-top: 15px;
                    display: flex;
                    justify-content: space-between;
                    font-size: 0.75rem;
                    color: #64748b;
                }
                .editor-header {
                    padding: 20px 30px;
                    border-bottom: 1px solid #334155;
                    background: rgba(15, 23, 42, 0.4);
                    display: flex;
                    justify-content: space-between;
                    align-items: flex-start;
                }
                .prompt-meta-details h2 { margin: 0 0 5px 0; font-size: 1.5rem; }
                .prompt-meta-details p { margin: 0; color: #94a3b8; font-size: 0.85rem; }
                .variables-container { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
                .variable-badge {
                    font-size: 0.75rem;
                    background: rgba(148, 163, 184, 0.1);
                    color: #94a3b8;
                    padding: 2px 8px;
                    border-radius: 4px;
                    font-family: monospace;
                }
                .editor-body { flex: 1; display: flex; overflow: hidden; }
                .textarea-wrapper {
                    flex: 1;
                    display: flex;
                    flex-direction: column;
                    border-right: 1px solid #334155;
                }
                .textarea-header {
                    padding: 10px 20px;
                    background: rgba(15, 23, 42, 0.2);
                    border-bottom: 1px solid #334155;
                    font-size: 0.8rem;
                    color: #64748b;
                    display: flex;
                    justify-content: space-between;
                }
                .code-textarea {
                    flex: 1;
                    background: #090d16;
                    color: #e2e8f0;
                    border: none;
                    padding: 20px;
                    font-family: 'Fira Code', monospace;
                    font-size: 0.9rem;
                    line-height: 1.6;
                    resize: none;
                    outline: none;
                }
                .history-sidebar {
                    width: 280px;
                    display: flex;
                    flex-direction: column;
                    background: rgba(15, 23, 42, 0.2);
                    overflow-y: auto;
                    flex-shrink: 0;
                }
                .history-header {
                    padding: 15px 20px;
                    border-bottom: 1px solid #334155;
                    font-weight: 600;
                    font-size: 0.9rem;
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                }
                .history-timeline { padding: 20px; display: flex; flex-direction: column; gap: 15px; }
                .timeline-item {
                    border-left: 2px solid #334155;
                    padding-left: 15px;
                    position: relative;
                    padding-bottom: 5px;
                }
                .timeline-item::after {
                    content: '';
                    position: absolute;
                    left: -6px;
                    top: 4px;
                    width: 10px;
                    height: 10px;
                    border-radius: 50%;
                    background: #475569;
                    border: 2px solid #020617;
                    transition: 0.3s;
                }
                .timeline-item.active::after {
                    background: #38bdf8;
                    box-shadow: 0 0 10px #38bdf8;
                }
                .timeline-version { font-size: 0.85rem; font-weight: 600; color: #f8fafc; display: flex; justify-content: space-between; align-items: center; }
                .timeline-date { font-size: 0.7rem; color: #64748b; }
                .timeline-desc { font-size: 0.75rem; color: #94a3b8; margin: 4px 0 8px 0; line-height: 1.3; }
                .timeline-actions { display: flex; gap: 10px; }
                .action-link { font-size: 0.75rem; color: #38bdf8; cursor: pointer; text-decoration: none; transition: 0.3s; }
                .action-link:hover { color: #818cf8; }
                
                .editor-footer {
                    padding: 20px 30px;
                    border-top: 1px solid #334155;
                    background: rgba(15, 23, 42, 0.4);
                }
                .save-form { display: flex; gap: 15px; align-items: center; }
                .input-group { display: flex; flex-direction: column; gap: 4px; }
                .input-field {
                    background: #090d16;
                    border: 1px solid #334155;
                    border-radius: 6px;
                    padding: 8px 12px;
                    color: #f8fafc;
                    font-family: inherit;
                    outline: none;
                    font-size: 0.85rem;
                }
                .input-field:focus { border-color: #38bdf8; }
                
                .ep-btn {
                    background: linear-gradient(135deg, #38bdf8, #818cf8);
                    color: #020617;
                    border: none;
                    border-radius: 8px;
                    padding: 10px 24px;
                    font-weight: 600;
                    cursor: pointer;
                    font-family: inherit;
                    transition: 0.3s;
                    font-size: 0.9rem;
                    box-shadow: 0 4px 15px rgba(56, 189, 248, 0.3);
                }
                .ep-btn:hover {
                    opacity: 0.95;
                    transform: translateY(-1px);
                    box-shadow: 0 6px 20px rgba(56, 189, 248, 0.4);
                }
                .ep-btn-secondary {
                    background: #1e293b;
                    color: #f8fafc;
                    border: 1px solid #334155;
                    box-shadow: none;
                }
                .ep-btn-secondary:hover { background: #334155; box-shadow: none; }
                
                /* Modal */
                .modal-overlay {
                    position: fixed;
                    top: 0; left: 0;
                    width: 100vw; height: 100vh;
                    background: rgba(2, 6, 23, 0.8);
                    backdrop-filter: blur(8px);
                    z-index: 100;
                    display: flex;
                    align-items: center;
                    justify-content: center;
                    opacity: 0;
                    pointer-events: none;
                    transition: 0.3s;
                }
                .modal-overlay.open { opacity: 1; pointer-events: auto; }
                .diff-modal {
                    width: 90%; height: 80%;
                    background: #0f172a;
                    border: 1px solid #334155;
                    border-radius: 16px;
                    display: flex;
                    flex-direction: column;
                    overflow: hidden;
                    box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.5);
                }
                .diff-header {
                    padding: 20px 30px;
                    border-bottom: 1px solid #334155;
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                }
                .diff-body { flex: 1; display: flex; overflow: hidden; background: #090d16; }
                .diff-pane { flex: 1; display: flex; flex-direction: column; overflow: hidden; border-right: 1px solid #334155; }
                .diff-pane:last-child { border-right: none; }
                .diff-pane-title { padding: 10px 20px; background: rgba(15, 23, 42, 0.5); border-bottom: 1px solid #334155; font-size: 0.8rem; color: #38bdf8; font-weight: 600; }
                .diff-content { flex: 1; padding: 20px; font-family: monospace; font-size: 0.85rem; line-height: 1.6; overflow-y: auto; white-space: pre-wrap; color: #cbd5e1; }
                
                .toast-notification {
                    position: fixed;
                    bottom: 30px; right: 30px;
                    background: rgba(15, 23, 42, 0.85);
                    border-left: 4px solid #34d399;
                    padding: 15px 25px;
                    border-radius: 6px;
                    box-shadow: 0 10px 35px rgba(0, 0, 0, 0.4);
                    z-index: 1000;
                    display: flex;
                    align-items: center;
                    gap: 15px;
                    backdrop-filter: blur(10px);
                    transition: all 0.3s ease;
                }
                .toast-notification.danger { border-left-color: #ef4444; }
                "#
            </style>

            
            <div class="logo-header">
                <div class="logo-title">"✍️ HSA-Agent 思维链管理中心"</div>
                <A href="/portal" class="back-link">"🏠 返回指挥门户"</A>
            </div>

            <div class="layout-workspace">
                <PromptList
                    prompts_res=prompts_res
                    active_prompt_id=active_prompt_id
                    set_active_prompt_id=set_active_prompt_id
                    on_refresh_list=Callback::new(on_refresh_list)
                />

                <PromptDetailPane
                    active_prompt_id=active_prompt_id
                    details_res=details_res
                    history_res=history_res
                    editor_content=editor_content
                    set_editor_content=set_editor_content
                    new_version=new_version
                    set_new_version=set_new_version
                    new_description=new_description
                    set_new_description=set_new_description
                    on_save=Callback::new(on_save)
                    on_rollback=Callback::new(on_rollback)
                    on_compare=Callback::new(on_compare)
                    on_toggle_diff_checkbox=Callback::new(move |(ver, is_checked)| on_toggle_diff_checkbox(ver, is_checked))
                />
            </div>

            <PromptCompareModal
                show=MaybeSignal::derive(move || diff_modal_open.get())
                diff_data_state=diff_data_state
                on_close=Callback::new(move |_| set_diff_modal_open.set(false))
            />

            <ToastNotification
                toast_msg=toast_msg
                toast_type=toast_type
            />
        </div>
    }
}

#[component]
fn PromptList(
    prompts_res: Resource<usize, Result<crate::api::client::PromptListResponse, String>>,
    active_prompt_id: ReadSignal<Option<String>>,
    set_active_prompt_id: WriteSignal<Option<String>>,
    on_refresh_list: Callback<ev::MouseEvent>,
) -> impl IntoView {
    view! {
        <div class="left-pane">
            <button class="ep-btn ep-btn-secondary" style="margin-bottom: 10px;" on:click=move |ev| on_refresh_list.call(ev)>"🔄 刷新列表"</button>
            
            <Suspense fallback=move || view! { <div style="color: #64748b; text-align: center;">"加载 CoT 列表中..."</div> }>
                {move || prompts_res.get().map(|res| match res {
                    Ok(data) => {
                        data.prompts.into_iter().map(|p| {
                            let active_id = active_prompt_id.get();
                            let is_active = active_id.is_some() && active_id.unwrap() == p.id;
                            let card_class = if is_active { "prompt-card active" } else { "prompt-card" };
                            let p_id_clone = p.id.clone();
                            
                            view! {
                                <div class=card_class on:click=move |_| set_active_prompt_id.set(Some(p_id_clone.clone()))>
                                    <h3>
                                        <span>{p.id.clone()}</span>
                                        <span class="prompt-version-tag">"v" {p.version}</span>
                                    </h3>
                                    <p>{p.description}</p>
                                    <div class="prompt-card-footer">
                                        <span>"📂 变量数: " {p.variables.len()}</span>
                                        <span>{p.last_modified.split_whitespace().next().unwrap_or("—").to_string()}</span>
                                    </div>
                                </div>
                            }
                        }).collect_view()
                    }
                    Err(_) => view! { <div style="color: #ef4444;">"无法拉取后端模板"</div> }.into_view()
                })}
            </Suspense>
        </div>
    }
}

#[component]
fn PromptDetailPane(
    active_prompt_id: ReadSignal<Option<String>>,
    details_res: Resource<(Option<String>, usize), Result<crate::api::client::PromptDetailResponse, String>>,
    history_res: Resource<(Option<String>, usize), Result<crate::api::client::PromptHistoryResponse, String>>,
    editor_content: ReadSignal<String>,
    set_editor_content: WriteSignal<String>,
    new_version: ReadSignal<String>,
    set_new_version: WriteSignal<String>,
    new_description: ReadSignal<String>,
    set_new_description: WriteSignal<String>,
    on_save: Callback<ev::MouseEvent>,
    on_rollback: Callback<String>,
    on_compare: Callback<ev::MouseEvent>,
    on_toggle_diff_checkbox: Callback<(String, bool)>,
) -> impl IntoView {
    view! {
        <div class="right-pane">
            {move || active_prompt_id.get().map(|_pid| {
                view! {
                    <Suspense fallback=move || view! { <div style="padding: 40px; color: #64748b;">"正在挂载代码编辑器..."</div> }>
                        {move || details_res.get().map(|res| match res {
                            Ok(resp) => {
                                let detail = resp.data;
                                view! {
                                    <PromptEditor
                                        detail=detail
                                        history_res=history_res
                                        editor_content=editor_content
                                        set_editor_content=set_editor_content
                                        new_version=new_version
                                        set_new_version=set_new_version
                                        new_description=new_description
                                        set_new_description=set_new_description
                                        on_save=on_save
                                        on_rollback=on_rollback
                                        on_compare=on_compare
                                        on_toggle_diff_checkbox=on_toggle_diff_checkbox
                                    />
                                }.into_view()
                            }
                            Err(err) => view! { <div style="padding: 40px; color:#ef4444;">"细节挂载出错: " {err}</div> }.into_view()
                        })}
                    </Suspense>
                }
            }).unwrap_or_else(|| {
                view! {
                    <div class="right-pane" style="align-items:center; justify-content:center; gap:15px; color:#475569;">
                        <span style="font-size:3.5rem;">"✍️"</span>
                        <h3>"请在左侧选择一个提示词模板进行管理"</h3>
                        <p style="font-size:0.85rem; color:#334155; margin:0;">"支持在线热更新、热部署，无需重启服务即可完美注入工作流。"</p>
                    </div>
                }.into_view()
            })}
        </div>
    }
}

#[component]
fn PromptEditor(
    detail: PromptDetail,
    history_res: Resource<(Option<String>, usize), Result<crate::api::client::PromptHistoryResponse, String>>,
    editor_content: ReadSignal<String>,
    set_editor_content: WriteSignal<String>,
    new_version: ReadSignal<String>,
    set_new_version: WriteSignal<String>,
    new_description: ReadSignal<String>,
    set_new_description: WriteSignal<String>,
    on_save: Callback<ev::MouseEvent>,
    on_rollback: Callback<String>,
    on_compare: Callback<ev::MouseEvent>,
    on_toggle_diff_checkbox: Callback<(String, bool)>,
) -> impl IntoView {
    let char_count = move || editor_content.get().len();
    let current_version = std::rc::Rc::new(detail.version.clone());
    let detail_id = detail.id.clone();
    let detail_description = detail.description.clone();
    let detail_variables = detail.variables.clone();
    let detail_version = detail.version.clone();
    let detail_last_modified = detail.last_modified.clone();
    
    view! {
        <div style="display:flex; flex-direction:column; flex:1; overflow:hidden;">
            
            <div class="editor-header">
                <div class="prompt-meta-details">
                    <h2>{detail_id}</h2>
                    <p>{detail_description}</p>
                    <div class="variables-container">
                        {if detail_variables.is_empty() {
                            view! { <span style="font-size:0.75rem; color:#475569;">"（无输入变量）"</span> }.into_view()
                        } else {
                            detail_variables.iter().map(|v| view! { <span class="variable-badge">"{" {v.clone()} "}"</span> }).collect_view()
                        }}
                    </div>
                </div>
                <div style="text-align: right;">
                    <span class="prompt-version-tag" style="font-size: 0.85rem; padding: 4px 12px;">"v" {detail_version}</span>
                    <div style="font-size: 0.75rem; color: #64748b; margin-top: 8px;">"更新时间: " {detail_last_modified}</div>
                </div>
            </div>

            
            <div class="editor-body">
                
                <div class="textarea-wrapper">
                    <div class="textarea-header">
                        <span>"System Prompt Template"</span>
                        <span>"字符数: " {char_count}</span>
                    </div>
                    <textarea 
                        class="code-textarea"
                        prop:value=editor_content
                        on:input=move |ev| set_editor_content.set(event_target_value(&ev))
                    ></textarea>
                </div>

                
                <HistorySidebar
                    history_res=history_res
                    current_version=current_version
                    on_compare=on_compare
                    on_rollback=on_rollback
                    on_toggle_diff_checkbox=on_toggle_diff_checkbox
                />
            </div>

            
            <div class="editor-footer">
                <div class="save-form">
                    <div class="input-group" style="width: 120px;">
                        <label style="font-size: 0.75rem; color: #64748b;">"新版本号 (BUMP)"</label>
                        <input 
                            type="text" 
                            class="input-field" 
                            placeholder="e.g. 1.0.1"
                            prop:value=new_version
                            on:input=move |ev| set_new_version.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="input-group" style="flex: 1;">
                        <label style="font-size: 0.75rem; color: #64748b;">"更新描述 (Changelog)"</label>
                        <input 
                            type="text" 
                            class="input-field" 
                            placeholder="简述本次优化的考量与改进要点"
                            prop:value=new_description
                            on:input=move |ev| set_new_description.set(event_target_value(&ev))
                        />
                    </div>
                    <button class="ep-btn" style="align-self: flex-end;" on:click=move |ev| on_save.call(ev)>"💾 部署并热重载"</button>
                </div>
            </div>
        </div>
    }
}

#[component]
fn HistorySidebar(
    history_res: Resource<(Option<String>, usize), Result<crate::api::client::PromptHistoryResponse, String>>,
    current_version: std::rc::Rc<String>,
    on_compare: Callback<ev::MouseEvent>,
    on_rollback: Callback<String>,
    on_toggle_diff_checkbox: Callback<(String, bool)>,
) -> impl IntoView {
    view! {
        <div class="history-sidebar">
            <div class="history-header">
                <span>"📜 版本演进历史"</span>
                <button 
                    class="ep-btn ep-btn-secondary" 
                    style="font-size: 0.75rem; padding: 4px 8px; border-radius: 4px;"
                    on:click=move |ev| on_compare.call(ev)
                >
                    "比对选中"
                </button>
            </div>
            <div class="history-timeline">
                <Suspense fallback=move || view! { <div style="color: #64748b;">"回溯历史记录中..."</div> }>
                     {
                         let cur_ver_outer = current_version.clone();
                         move || {
                             let cur_ver_inner = cur_ver_outer.clone();
                             history_res.get().map(move |h_res| match h_res {
                                 Ok(hist_resp) => {
                                     if hist_resp.history.is_empty() {
                                         view! { <div style="font-size:0.75rem; color:#475569; text-align:center; padding:20px;">"当前为初始版，暂无历史修改记录。"</div> }.into_view()
                                     } else {
                                         let cur_ver_inner_map = cur_ver_inner.clone();
                                         hist_resp.history.into_iter().map(move |item| {
                                             let ver_clone = item.version.clone();
                                             let is_active = ver_clone == *cur_ver_inner_map;
                                             let item_class = if is_active { "timeline-item active" } else { "timeline-item" };
                                             let ver_rollback = ver_clone.clone();
                                             let ver_toggle = ver_clone.clone();

                                             view! {
                                                 <div class=item_class>
                                                     <div class="timeline-version">
                                                         <span>
                                                             <input 
                                                                 type="checkbox" 
                                                                 class="diff-checkbox" 
                                                                 style="margin-right: 8px; cursor: pointer;"
                                                                 on:change=move |ev| {
                                                                     let is_checked = event_target_checked(&ev);
                                                                     on_toggle_diff_checkbox.call((ver_toggle.clone(), is_checked));
                                                                 }
                                                             />
                                                             "v" {ver_clone} {if is_active { " (活动)" } else { "" }}
                                                         </span>
                                                         <span class="timeline-date">{item.last_modified.split_whitespace().next().unwrap_or("").to_string()}</span>
                                                     </div>
                                                     <div class="timeline-desc">{item.description}</div>
                                                     <div class="timeline-actions">
                                                         {if !is_active {
                                                             let r_ver = ver_rollback.clone();
                                                             Some(view! {
                                                                 <span class="action-link" on:click=move |_| on_rollback.call(r_ver.clone())>"⏪ 回滚至此版本"</span>
                                                             })
                                                         } else {
                                                             Some(view! { <span style="color:#64748b; font-size:0.75rem;">"当前运行中"</span> })
                                                         }}
                                                     </div>
                                                 </div>
                                             }.into_view()
                                         }).collect_view()
                                     }
                                 }
                                 Err(_) => view! { <div>"获取版本历史失败"</div> }.into_view()
                             })
                         }
                     }
                 </Suspense>
            </div>
        </div>
    }
}

#[component]
fn PromptCompareModal(
    #[prop(into)] show: MaybeSignal<bool>,
    diff_data_state: ReadSignal<Option<crate::api::client::PromptCompareResponse>>,
    on_close: Callback<ev::MouseEvent>,
) -> impl IntoView {
    view! {
        <div class=move || if show.get() { "modal-overlay open" } else { "modal-overlay" }>
            {move || diff_data_state.get().map(|diff| {
                view! {
                    <div class="diff-modal">
                        <div class="diff-header">
                            <div>
                                <h2 style="margin: 0; font-size: 1.3rem;">"提示词模板版本差异比对 (Diff Viewer)"</h2>
                                <p style="margin: 5px 0 0 0; font-size: 0.8rem; color: #94a3b8;">"比对 " {diff.prompt_id.clone()} " 的 v" {diff.version_a.clone()} " 与 v" {diff.version_b.clone()}</p>
                            </div>
                            <button class="ep-btn ep-btn-secondary" on:click=move |ev| on_close.call(ev)>"关闭窗口"</button>
                        </div>
                        <div class="diff-body">
                            <div class="diff-pane">
                                <div class="diff-pane-title">"版本 A (v" {diff.version_a.clone()} ") · " {diff.desc_a.clone()}</div>
                                <div class="diff-content">{diff.template_a.clone()}</div>
                            </div>
                            <div class="diff-pane">
                                <div class="diff-pane-title">"版本 B (v" {diff.version_b.clone()} ") · " {diff.desc_b.clone()}</div>
                                <div class="diff-content">{diff.template_b.clone()}</div>
                            </div>
                        </div>
                    </div>
                }
            })}
        </div>
    }
}

#[component]
fn ToastNotification(
    toast_msg: ReadSignal<Option<String>>,
    toast_type: ReadSignal<String>,
) -> impl IntoView {
    view! {
        {move || toast_msg.get().map(|msg| {
            let class_name = format!("toast-notification {}", toast_type.get());
            let icon = if toast_type.get() == "success" { "✅" } else { "❌" };
            view! {
                <div class=class_name>
                    <span>{icon}</span>
                    <span style="font-size: 0.9rem;">{msg}</span>
                </div>
            }
        })}
    }
}
