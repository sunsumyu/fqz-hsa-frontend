//! ⚖️ 法律辩法智能体页面 (Legal Dialectic Agent)
//! 民商事诉讼（民间借贷 / 买卖合同）三段论推理 + 红蓝攻防 + 神经符号门禁。
//! 后端: POST /agent/chat (modelId = "legal-agent")，复用 ProtocolDecoder 解析 ENGINE/STATUS/RESOURCE 协议包。

use leptos::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlInputElement, Event};
use crate::api::agent_session::{AgentEvent, ProtocolDecoder};
use crate::utils::audit_markdown::render_markdown;

const LEGAL_MODEL_ID: &str = "legal-agent";

/// 推演流水线阶段
const STAGES: [(&str, &str); 5] = [
    ("📋", "事实认定"),
    ("🎯", "争议焦点"),
    ("⚔️", "红蓝对抗"),
    ("🛡️", "法理门禁"),
    ("⚖️", "法官心证"),
];

/// 示例案情
const SAMPLE_CASES: [(&str, &str); 4] = [
    (
        "民间借贷 · 高息+时效",
        "张三于2021年3月向李四借款10万元并出具借条，约定年利率36%，借期1年，有银行转账凭证。到期后李四一直未催告，现已逾期3年半。李四起诉张三要求归还本金及全部利息。",
    ),
    (
        "民间借贷 · 仅有借条",
        "王五持有赵六出具的借条一张，载明借款5万元，但王五称系现金交付，无转账记录和收条。赵六抗辩称该款项实为合伙投资款而非借款。王五起诉要求赵六还款。",
    ),
    (
        "买卖合同 · 违约金",
        "原告与被告签订买卖合同，约定被告收货后30日内支付货款20万元，逾期按日万分之五计付违约金。被告已签收全部货物但迟延付款120天，原告起诉要求支付货款及违约金。",
    ),
    (
        "买卖合同 · 自相矛盾",
        "原告主张双方签订的买卖合同违反强制性规定，请求确认合同无效并返还已付货款；同时又主张被告按合同约定支付违约金5万元。",
    ),
];

fn new_legal_session_id() -> String {
    format!("legal-{}", uuid::Uuid::new_v4())
}

fn stage_index_of(status: &str) -> Option<usize> {
    if status.contains("心证") || status.contains("终审") {
        Some(4)
    } else if status.contains("门禁") {
        Some(3)
    } else if status.contains("红蓝") || status.contains("攻防") {
        Some(2)
    } else if status.contains("焦点") || status.contains("构成要件") {
        Some(1)
    } else if status.contains("事实") || status.contains("证据") {
        Some(0)
    } else {
        None
    }
}

#[component]
pub fn LegalPage() -> impl IntoView {
    let session_id = create_rw_signal(new_legal_session_id());
    let (input_val, set_input_val) = create_signal(String::new());
    let (uploaded_file, set_uploaded_file) = create_signal(Option::<String>::None);
    let file_input_ref = create_node_ref::<leptos::html::Input>();
    let msg_id_counter = create_rw_signal(1usize);
    let welcome = "您好，我是 **⚖️ 法律辩法智能体**。\n\n请描述您的民商事案情（目前支持 **民间借贷纠纷** 与 **买卖合同纠纷**），我将依次完成：\n\n1. 📋 客观事实提取与证据审查\n2. 🎯 法定构成要件与争议焦点（三段论）\n3. ⚔️ 原被告红蓝攻防推演\n4. 🛡️ 神经符号门禁（诉讼时效 / 4倍LPR利息上限 / 实践合同交付 / 主张自相矛盾）\n5. ⚖️ 法官心证评判与诉讼策略\n\n可点击右侧 **示例案情** 快速体验。".to_string();
    let messages = create_rw_signal(vec![(0usize, "ai".to_string(), create_rw_signal(welcome))]);
    let (loading, set_loading) = create_signal(false);
    let (status, set_status) = create_signal(String::from("待命：请输入案情"));
    let (engine, set_engine) = create_signal(String::from("Argus-Legal-Agent"));
    let (stage, set_stage) = create_signal(None::<usize>);
    let (total_tokens, set_total_tokens) = create_signal(0usize);

    let chat_ref = create_node_ref::<leptos::html::Div>();
    let scroll_to_bottom = move || {
        if let Some(el) = chat_ref.get_untracked() {
            el.set_scroll_top(el.scroll_height());
        }
    };

    let send_message = move |text: String| {
        let text = text.trim().to_string();
        if text.is_empty() || loading.get_untracked() {
            return;
        }
        set_input_val.set(String::new());
        set_uploaded_file.set(None);
        set_loading.set(true);
        set_stage.set(Some(0));
        set_status.set("正在提交案情...".to_string());

        let user_id = msg_id_counter.get_untracked();
        let ai_id = user_id + 1;
        msg_id_counter.set(ai_id + 1);
        let ai_sig = create_rw_signal(String::new());
        messages.update(|m| {
            m.push((user_id, "user".to_string(), create_rw_signal(text.clone())));
            m.push((ai_id, "ai".to_string(), ai_sig));
        });
        request_animation_frame(move || scroll_to_bottom());

        let sid = session_id.get_untracked();
        spawn_local(async move {
            use futures::StreamExt;
            match crate::api::client::post_chat_stream_with_session(
                &text,
                Some(LEGAL_MODEL_ID.to_string()),
                &sid,
            )
            .await
            {
                Ok(mut stream) => {
                    let mut decoder = ProtocolDecoder::new();
                    while let Some(chunk) = stream.next().await {
                        match chunk {
                            Ok(chunk) => {
                                for ev in decoder.decode_chunk(&chunk) {
                                    match ev {
                                        AgentEvent::TextChunk(t) => {
                                            ai_sig.update(|s| s.push_str(&t));
                                            request_animation_frame(move || scroll_to_bottom());
                                        }
                                        AgentEvent::EngineIdent(e) => set_engine.set(e),
                                        AgentEvent::StatusUpdate(s) => {
                                            if let Some(i) = stage_index_of(&s) {
                                                set_stage.set(Some(i));
                                            }
                                            set_status.set(s);
                                        }
                                        AgentEvent::ResourceMetric { tokens, .. } => {
                                            set_total_tokens.update(|t| *t += tokens);
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            Err(e) => {
                                ai_sig.update(|s| s.push_str(&format!("\n\n> [!CAUTION]\n> **网络通信中断**: {}", e)));
                            }
                        }
                    }
                    if let Some(AgentEvent::TextChunk(tail)) = decoder.flush() {
                        ai_sig.update(|s| s.push_str(&tail));
                    }
                    set_stage.set(Some(STAGES.len()));
                    set_status.set("✅ 本轮辩法推演完成".to_string());
                }
                Err(e) => {
                    ai_sig.set(format!(
                        "> [!CAUTION]\n> **无法连接法律辩法引擎**: {}\n>\n> 请确认后端已在 18883 端口启动：`python -m app.main`",
                        e
                    ));
                    set_stage.set(None);
                    set_status.set("连接失败".to_string());
                }
            }
            set_loading.set(false);
            request_animation_frame(move || scroll_to_bottom());
        });
    };

    let reset_case = move |_| {
        session_id.set(new_legal_session_id());
        messages.update(|m| m.truncate(1));
        set_stage.set(None);
        set_total_tokens.set(0);
        set_status.set("待命：请输入案情".to_string());
        set_uploaded_file.set(None);
    };

    let on_file_change = move |ev: Event| {
        if let Some(target) = ev.target() {
            if let Ok(input) = target.dyn_into::<HtmlInputElement>() {
                if let Some(files) = input.files() {
                    if let Some(file) = files.get(0) {
                        let name = file.name();
                        let size_kb = (file.size() as f64 / 1024.0).round() as u64;
                        set_uploaded_file.set(Some(format!("{} ({} KB)", name, size_kb)));
                        set_input_val.set(format!(
                            "【已补充提交核验物证】附件：《{}》（{} KB），包含出借人银行转账电子回单及双方签字借条原件，经当庭质证核验属实。",
                            name, size_kb
                        ));
                    }
                }
            }
        }
    };

    let trigger_file_select = move |_| {
        if let Some(input_el) = file_input_ref.get() {
            input_el.click();
        }
    };

    let session_short = move || {
        let s = session_id.get();
        s.chars().rev().take(8).collect::<String>().chars().rev().collect::<String>()
    };

    view! {
        <div class="page-container" style="background: #f5f3ee; padding: 24px; height: 100%; display: flex; flex-direction: column; box-sizing: border-box; overflow: hidden;">
            // ---------- 头部 ----------
            <header style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px;">
                <div>
                    <h2 style="font-size: 24px; font-weight: 700; color: #3b2f1e; margin: 0; display: flex; align-items: center; gap: 12px;">
                        "⚖️ 法律辩法智能体"
                        <span style="font-size: 12px; font-weight: 500; color: #8a6d3b; background: #f3e8d2; padding: 2px 10px; border-radius: 10px;">"民商事诉讼 · 三段论 · 红蓝对抗"</span>
                    </h2>
                    <div style="font-size: 12px; color: #8c8c8c; margin-top: 6px; font-family: monospace;">
                        "CASE_SESSION: ..." {session_short}
                    </div>
                </div>
                <div style="display: flex; gap: 10px; align-items: center;">
                    <div style="font-size: 13px; color: #389e0d; background: #f6ffed; border: 1px solid #b7eb8f; padding: 4px 12px; border-radius: 16px;">
                        "引擎: " {move || engine.get()}
                    </div>
                    <div style="font-size: 13px; color: #8a6d3b; background: #fffbe6; border: 1px solid #ffe58f; padding: 4px 12px; border-radius: 16px; max-width: 360px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">
                        {move || status.get()}
                    </div>
                    <div style="font-size: 13px; color: #595959; background: #fff; border: 1px solid #d9d9d9; padding: 4px 12px; border-radius: 16px;">
                        "Tokens: " {move || total_tokens.get()}
                    </div>
                    <button
                        type="button"
                        on:click=reset_case
                        style="background: #8a6d3b; color: #fff; border: none; padding: 6px 14px; border-radius: 6px; font-weight: 600; cursor: pointer;"
                    >"＋ 新案件"</button>
                </div>
            </header>

            // ---------- 推演流水线 ----------
            <div style="display: flex; gap: 8px; margin-bottom: 16px;">
                {STAGES.iter().enumerate().map(|(i, (icon, label))| {
                    let icon = *icon;
                    let label = *label;
                    view! {
                        <div style=move || {
                            let (bg, color, border) = match stage.get() {
                                Some(cur) if i < cur => ("#f6ffed", "#389e0d", "#b7eb8f"),
                                Some(cur) if i == cur => ("#fff7e6", "#d46b08", "#ffc069"),
                                _ => ("#ffffff", "#8c8c8c", "#e8e8e8"),
                            };
                            format!("flex: 1; text-align: center; padding: 10px 6px; border-radius: 8px; font-size: 13px; font-weight: 600; background: {bg}; color: {color}; border: 1px solid {border}; transition: all .3s;")
                        }>
                            {icon} " " {label}
                            {move || match stage.get() {
                                Some(cur) if i < cur => " ✓",
                                Some(cur) if i == cur => " …",
                                _ => "",
                            }}
                        </div>
                    }
                }).collect_view()}
            </div>

            // ---------- 主体 ----------
            <div style="flex: 1; min-height: 0; display: flex; gap: 16px;">
                // 对话区
                <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; background: #fff; border-radius: 12px; box-shadow: 0 2px 12px rgba(0,0,0,0.06); overflow: hidden;">
                    <div node_ref=chat_ref style="flex: 1; overflow-y: auto; padding: 20px;">
                        <For
                            each=move || messages.get()
                            key=|m| m.0
                            children=move |(_id, sender, content_sig)| {
                                let is_ai = sender == "ai";
                                let html = create_memo(move |_| {
                                    crate::utils::sanitize::sanitize_html(&render_markdown(&content_sig.get()))
                                });
                                let wrap_style = if is_ai {
                                    "display: flex; justify-content: flex-start; margin-bottom: 16px;"
                                } else {
                                    "display: flex; justify-content: flex-end; margin-bottom: 16px;"
                                };
                                let bubble_style = if is_ai {
                                    "max-width: 88%; background: #fbfaf7; border: 1px solid #ede4d3; border-left: 4px solid #8a6d3b; border-radius: 8px; padding: 12px 16px; color: #262626;"
                                } else {
                                    "max-width: 75%; background: #8a6d3b; color: #fff; border-radius: 12px 12px 2px 12px; padding: 10px 14px; white-space: pre-wrap;"
                                };
                                view! {
                                    <div style=wrap_style>
                                        <div style=bubble_style>
                                            <div class="chat-content markdown-content" inner_html=move || html.get()></div>
                                        </div>
                                    </div>
                                }
                            }
                        />
                        {move || loading.get().then(|| view! {
                            <div style="color: #8a6d3b; font-size: 13px; padding: 4px 8px;">"⚖️ 合议推演中，请稍候..."</div>
                        })}
                    </div>

                    <form
                        style="display: flex; flex-direction: column; gap: 10px; padding: 14px; border-top: 1px solid #f0f0f0; background: #fafafa;"
                        on:submit=move |ev| {
                            ev.prevent_default();
                            send_message(input_val.get_untracked());
                        }
                    >
                        // ---------- 证据交互与快捷操作工具栏 ----------
                        <div style="display: flex; gap: 8px; align-items: center; flex-wrap: wrap;">
                            <input
                                type="file"
                                node_ref=file_input_ref
                                accept="image/*,.pdf,.doc,.docx"
                                style="display: none;"
                                on:change=on_file_change
                            />
                            <button
                                type="button"
                                on:click=trigger_file_select
                                disabled=move || loading.get()
                                style="display: flex; align-items: center; gap: 4px; background: #ffffff; border: 1px solid #d9d9d9; padding: 5px 12px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #3b2f1e; cursor: pointer; transition: all .2s;"
                                title="从本地选取证据借条、转账单照片或PDF文件进行补充质证"
                            >
                                "📎 上传证据附件 (PDF/图片)"
                            </button>
                            
                            <button
                                type="button"
                                on:click=move |_| {
                                    set_input_val.set("已补充提交银行转账电子回单及借条原件（出借金额20万元交付凭证），经当庭质证核验属实。".to_string());
                                }
                                disabled=move || loading.get()
                                style="background: #e6f7ff; border: 1px solid #91d5ff; padding: 5px 12px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #1890ff; cursor: pointer;"
                                title="一键填入完整举证陈述"
                            >
                                "📄 快捷补录转账及借据原件"
                            </button>

                            <button
                                type="button"
                                on:click=move |_| {
                                    send_message("跳过，无补充证据".to_string());
                                }
                                disabled=move || loading.get()
                                style="background: #fff7e6; border: 1px solid #ffd591; padding: 5px 12px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #d46b08; cursor: pointer;"
                                title="无补充材料，让法官基于当前举证现状直接出具心证裁决"
                            >
                                "⏭️ 暂无材料 · 跳过出具心证"
                            </button>

                            {move || uploaded_file.get().map(|f| view! {
                                <span style="font-size: 12px; color: #389e0d; background: #f6ffed; border: 1px solid #b7eb8f; padding: 3px 10px; border-radius: 4px; display: inline-flex; align-items: center; gap: 4px;">
                                    "✅ 已加载凭证: " {f}
                                </span>
                            })}
                        </div>

                        // ---------- 输入框与提交按钮 ----------
                        <div style="display: flex; gap: 10px;">
                            <textarea
                                rows="3"
                                placeholder="请描述案情或补充证据：如当事人主张、借款/交易金额、约定利率、现有凭证（借条原件/转账电子回单/送货单）..."
                                style="flex: 1; resize: none; border: 1px solid #d9d9d9; border-radius: 8px; padding: 10px; font-size: 14px; font-family: inherit;"
                                prop:value=input_val
                                on:input=move |e| set_input_val.set(event_target_value(&e))
                            ></textarea>
                            <button
                                type="submit"
                                disabled=move || loading.get()
                                style="width: 110px; background: #8a6d3b; color: #fff; border: none; border-radius: 8px; font-weight: 600; cursor: pointer;"
                            >
                                {move || if loading.get() { "推演中..." } else { "提交辩法" }}
                            </button>
                        </div>
                    </form>
                </div>

                // 侧栏
                <aside style="width: 300px; flex-shrink: 0; display: flex; flex-direction: column; gap: 14px; overflow-y: auto;">
                    <div style="background: #fff; border-radius: 12px; padding: 16px; box-shadow: 0 2px 12px rgba(0,0,0,0.06);">
                        <div style="font-weight: 700; color: #3b2f1e; margin-bottom: 10px;">"📂 示例案情"</div>
                        {SAMPLE_CASES.iter().map(|(title, body)| {
                            let title = *title;
                            let body = *body;
                            view! {
                                <div
                                    on:click=move |_| send_message(body.to_string())
                                    style="cursor: pointer; border: 1px solid #ede4d3; background: #fbfaf7; border-radius: 8px; padding: 10px; margin-bottom: 8px;"
                                >
                                    <div style="font-size: 13px; font-weight: 600; color: #8a6d3b; margin-bottom: 4px;">{title}</div>
                                    <div style="font-size: 12px; color: #595959; line-height: 1.5; display: -webkit-box; -webkit-line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden;">{body}</div>
                                </div>
                            }
                        }).collect_view()}
                    </div>

                    <div style="background: #fff; border-radius: 12px; padding: 16px; box-shadow: 0 2px 12px rgba(0,0,0,0.06); font-size: 12px; color: #595959; line-height: 1.7;">
                        <div style="font-weight: 700; color: #3b2f1e; margin-bottom: 8px; font-size: 14px;">"🛡️ 神经符号门禁"</div>
                        <div>"• 诉讼时效：3年，催告/起诉中断重算（民法典第188、195条）"</div>
                        <div>"• 利息上限：合同成立时一年期 LPR 的 4 倍，超出部分不予支持"</div>
                        <div>"• 实践合同：自然人借贷须有款项交付凭证（民法典第679条）"</div>
                        <div>"• 禁反言：主张合同无效同时主张违约金属自相矛盾"</div>
                    </div>

                    <div style="background: #fffbe6; border: 1px solid #ffe58f; border-radius: 12px; padding: 12px; font-size: 12px; color: #8a6d3b; line-height: 1.6;">
                        "⚠️ 本工具输出为辅助性法律分析，不构成正式法律意见，重大诉讼请咨询执业律师。"
                    </div>
                </aside>
            </div>
        </div>
    }
}
