use leptos::*;
use crate::api::client::PromptCompareResponse;

#[component]
pub fn PromptDiffModal(
    #[prop(into)] show: MaybeSignal<bool>,
    diff_data_state: ReadSignal<Option<PromptCompareResponse>>,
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
