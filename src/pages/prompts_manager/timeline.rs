use leptos::*;
use std::rc::Rc;
use crate::api::client::PromptHistoryResponse;

#[component]
pub fn PromptTimelineView(
    history_res: Resource<(Option<String>, usize), Result<PromptHistoryResponse, String>>,
    current_version: Rc<String>,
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
