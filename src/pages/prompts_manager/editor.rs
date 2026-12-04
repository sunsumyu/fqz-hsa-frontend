use leptos::*;
use std::rc::Rc;
use crate::api::client::{PromptDetail, PromptDetailResponse, PromptHistoryResponse};
use super::timeline::PromptTimelineView;

#[component]
pub fn PromptEditorPane(
    active_prompt_id: ReadSignal<Option<String>>,
    details_res: Resource<(Option<String>, usize), Result<PromptDetailResponse, String>>,
    history_res: Resource<(Option<String>, usize), Result<PromptHistoryResponse, String>>,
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
    history_res: Resource<(Option<String>, usize), Result<PromptHistoryResponse, String>>,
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
    let current_version = Rc::new(detail.version.clone());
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

                <PromptTimelineView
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
