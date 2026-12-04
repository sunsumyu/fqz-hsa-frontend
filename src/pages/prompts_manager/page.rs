use leptos::*;
use leptos_router::A;
use crate::api::client::{
    get_prompts_list, get_prompt_details, get_prompt_history,
    save_prompt, rollback_prompt, compare_prompts,
    PromptSaveRequest, PromptRollbackRequest, PromptCompareResponse
};
use crate::components::toast::{toast_success, toast_error, toast_warning};
use super::version::PromptVersion;
use super::styles::PROMPT_MANAGER_CSS;
use super::sidebar::PromptListSidebar;
use super::editor::PromptEditorPane;
use super::diff_modal::PromptDiffModal;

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
    let (diff_data_state, set_diff_data_state) = create_signal(None::<PromptCompareResponse>);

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

    // Synchronize editor text & automatic version bump via Value Object
    create_effect(move |_| {
        if let Some(Ok(res)) = details_res.get() {
            let detail = res.data;
            set_editor_content.set(detail.system_template.clone());
            
            // Value Object: prompt version bump suggestion (e.g. 1.0.0 -> 1.0.1)
            let bumped = PromptVersion::parse(&detail.version).bump_patch();
            set_new_version.set(bumped.to_version_string());

            set_new_description.set(String::new());
            set_selected_diff_versions.set(Vec::new());
        }
    });

    let on_refresh_list = move |_| {
        set_refresh_trigger.update(|n| *n += 1);
        toast_success("刷新成功");
    };

    let on_save = move |_| {
        let prompt_id = match active_prompt_id.get_untracked() {
            Some(pid) => pid,
            None => return,
        };
        let version = new_version.get_untracked();
        let description = new_description.get_untracked();
        let system_template = editor_content.get_untracked();

        if version.trim().is_empty() {
            toast_error("❌ 版本号不能为空");
            return;
        }

        spawn_local(async move {
            let req = PromptSaveRequest {
                prompt_id,
                version,
                description,
                system_template,
                variables: Vec::new(),
                has_messages_placeholder: true,
                human_suffix: None,
            };
            match save_prompt(&req).await {
                Ok(res) => {
                    if res.ok {
                        toast_success(res.message);
                        set_refresh_trigger.update(|n| *n += 1);
                    } else {
                        toast_error("❌ 保存失败");
                    }
                }
                Err(err) => {
                    toast_error(format!("❌ 连接失败: {}", err));
                }
            }
        });
    };

    let on_rollback = move |target_ver: String| {
        let prompt_id = match active_prompt_id.get_untracked() {
            Some(pid) => pid,
            None => return,
        };
        
        spawn_local(async move {
            let req = PromptRollbackRequest {
                prompt_id,
                target_version: target_ver,
            };
            match rollback_prompt(&req).await {
                Ok(res) => {
                    if res.ok {
                        toast_success(res.message);
                        set_refresh_trigger.update(|n| *n += 1);
                    } else {
                        toast_error("❌ 回滚失败");
                    }
                }
                Err(err) => {
                    toast_error(format!("❌ 连接失败: {}", err));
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
            toast_warning("⚠️ 请选择恰好 2 个版本进行差异比对！");
            return;
        }

        let prompt_id = match active_prompt_id.get_untracked() {
            Some(pid) => pid,
            None => return,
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
                        toast_error("❌ 获取版本比对失败");
                    }
                }
                Err(err) => {
                    toast_error(format!("❌ 比对失败: {}", err));
                }
            }
        });
    };

    view! {
        <div class="prompts-manager-container">
            <style>{PROMPT_MANAGER_CSS}</style>
            
            <div class="logo-header">
                <div class="logo-title">"✍️ HSA-Agent 思维链管理中心"</div>
                <A href="/portal" class="back-link">"🏠 返回指挥门户"</A>
            </div>

            <div class="layout-workspace">
                <PromptListSidebar
                    prompts_res=prompts_res
                    active_prompt_id=active_prompt_id
                    set_active_prompt_id=set_active_prompt_id
                    on_refresh_list=Callback::new(on_refresh_list)
                />

                <PromptEditorPane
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

            <PromptDiffModal
                show=MaybeSignal::derive(move || diff_modal_open.get())
                diff_data_state=diff_data_state
                on_close=Callback::new(move |_| set_diff_modal_open.set(false))
            />
        </div>
    }
}
