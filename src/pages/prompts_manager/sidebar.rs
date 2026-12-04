use leptos::*;
use crate::api::client::PromptListResponse;

#[component]
pub fn PromptListSidebar(
    prompts_res: Resource<usize, Result<PromptListResponse, String>>,
    active_prompt_id: ReadSignal<Option<String>>,
    set_active_prompt_id: WriteSignal<Option<String>>,
    on_refresh_list: Callback<ev::MouseEvent>,
) -> impl IntoView {
    view! {
        <div class="left-pane">
            <button 
                class="ep-btn ep-btn-secondary" 
                style="margin-bottom: 10px;" 
                on:click=move |ev| on_refresh_list.call(ev)
            >
                "🔄 刷新列表"
            </button>
            
            <Suspense fallback=move || view! { <div style="color: #64748b; text-align: center;">"加载 CoT 列表中..."</div> }>
                {move || prompts_res.get().map(|res| match res {
                    Ok(data) => {
                        data.prompts.into_iter().map(|p| {
                            let active_id = active_prompt_id.get();
                            let is_active = active_id.as_ref() == Some(&p.id);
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
