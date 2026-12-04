use leptos::*;
use leptos_router::use_navigate;
use crate::components::data_table::{DataTable, TableColumn};
use crate::components::modal::Modal;
use crate::components::template_editor::TemplateEditor;
use crate::api::models::{
    InspectionTask, InspectionTasksNoteAttrValVO, InspectionTasksNotePunishSubmitReq,
    InspectionTasksNotePunishSubmitSubReq, InsInquiredReq, InsAppealReq, WrapperResponse, PageVO, InspectionTasksReq,
};
use crate::pages::punishment_stage::engine::{PunishmentStageKind, StageDescriptor, StageWorkflowEngine};

#[component]
pub fn PunishmentStageView(stage: PunishmentStageKind) -> impl IntoView {
    let desc = StageDescriptor::for_stage(stage);

    // 弹窗与选中任务状态
    let (show_action_modal, set_show_action_modal) = create_signal(false);
    let (show_doc_editor, set_show_doc_editor) = create_signal(false);
    let (selected_task, set_selected_task) = create_signal(None::<InspectionTask>);

    // 特异性表单状态（由描述符决定是否呈现）
    let (compulsory_measure, set_compulsory_measure) = create_signal(false);
    let (audit_conclusion, set_audit_conclusion) = create_signal(1i32); // 1: 通过, 2: 退回, 3: 不予处罚
    let (opinion_text, set_opinion_text) = create_signal(String::new());
    let (reqs_data, set_reqs_data) = create_signal(Vec::<InspectionTasksNoteAttrValVO>::new());

    // 过滤与分页
    let (filter_no, set_filter_no) = create_signal(String::new());
    let (filter_name, set_filter_name) = create_signal(String::new());
    let (page_num, set_page_num) = create_signal(1i32);

    let status_code = desc.status_code;

    // 数据源 Resource
    let task_resource = create_resource(
        move || (filter_no.get(), filter_name.get(), page_num.get()),
        move |(f_no, f_name, p_num)| async move {
            let req = PageVO {
                condition: InspectionTasksReq {
                    inspection_status: status_code,
                    inspection_no: if f_no.is_empty() { None } else { Some(f_no) },
                    inspection_name: if f_name.is_empty() { None } else { Some(f_name) },
                    ..Default::default()
                },
                page_num: p_num,
                page_size: 10,
            };
            crate::api::client::get_punish_tasks_page(&req)
                .await
                .map(|p| p.data)
                .unwrap_or_default()
        }
    );

    let cases = move || task_resource.get().unwrap_or_default();

    // 主操作提交处理
    let handle_primary_submit = move |_| {
        let task_id = selected_task.get().and_then(|t| t.id).unwrap_or(0);
        if let Err(err_msg) = StageWorkflowEngine::validate_transition(stage, task_id) {
            crate::components::toast::toast_error(err_msg);
            return;
        }

        let desc_clone = desc.clone();
        let next_route_opt = desc.next_route;

        spawn_local(async move {
            let success: Result<bool, String> = match stage {
                PunishmentStageKind::Filing => {
                    let mut reqs = vec![];
                    reqs.push(InspectionTasksNoteAttrValVO {
                        id: None,
                        inspection_id: Some(task_id),
                        template_id: Some(desc_clone.template_id.as_i32()),
                        field_name: Some("是否采取行政强制措施".to_string()),
                        field_attr: Some("compulsoryMeasure".to_string()),
                        field_value: Some(if compulsory_measure.get() { "1".to_string() } else { "0".to_string() }),
                        field_type: Some(1),
                        field_class: None,
                        required: Some(false),
                    });
                    let req = InspectionTasksNotePunishSubmitSubReq {
                        inspection_id: task_id,
                        template_id: desc_clone.template_id.as_i32(),
                        legal_audit: 1,
                        reqs,
                    };
                    crate::api::client::post::<_, WrapperResponse<bool>>(desc_clone.submit_endpoint, &req)
                        .await
                        .map(|r| r.data.unwrap_or(true))
                }
                PunishmentStageKind::Investigation => {
                    let req = InsInquiredReq {
                        inspection_id: task_id,
                        template_id: desc_clone.template_id.as_i32(),
                        compulsory_measure: if compulsory_measure.get() { 1 } else { 2 },
                        reqs: reqs_data.get(),
                    };
                    crate::api::client::post::<_, WrapperResponse<bool>>(desc_clone.submit_endpoint, &req)
                        .await
                        .map(|r| r.data.unwrap_or(true))
                }
                PunishmentStageKind::Appeal => {
                    let req = InsAppealReq {
                        inspection_id: task_id,
                        template_id: desc_clone.template_id.as_i32(),
                        reqs: reqs_data.get(),
                        audit_conclusion: audit_conclusion.get(),
                        audit_opinion: if opinion_text.get().is_empty() { "维持原判".to_string() } else { opinion_text.get() },
                    };
                    crate::api::client::post::<_, WrapperResponse<bool>>(desc_clone.submit_endpoint, &req)
                        .await
                        .map(|r| r.data.unwrap_or(true))
                }
                _ => {
                    let req = InspectionTasksNotePunishSubmitReq {
                        inspection_id: task_id,
                        template_id: desc_clone.template_id.as_i32(),
                        reqs: reqs_data.get(),
                    };
                    crate::api::client::post::<_, WrapperResponse<bool>>(desc_clone.submit_endpoint, &req)
                        .await
                        .map(|r| r.data.unwrap_or(true))
                }
            };

            match success {
                Ok(_) => {
                    crate::components::toast::toast_success(format!("{}处理成功！", desc_clone.title));
                    set_show_action_modal.set(false);
                    set_show_doc_editor.set(false);
                    task_resource.refetch();
                    if let Some(target) = next_route_opt {
                        let navigate = use_navigate();
                        navigate(target, Default::default());
                    }
                }
                Err(e) => {
                    crate::components::toast::toast_error(format!("提交失败: {}", e));
                }
            }
        });
    };

    // 次级操作处理（如不予立案、中止调查）
    let handle_secondary_submit = move |_| {
        let task_id = selected_task.get().and_then(|t| t.id).unwrap_or(0);
        let endpoint = match desc.secondary_endpoint {
            Some(ep) => ep,
            None => return,
        };

        let req = InspectionTasksNotePunishSubmitReq {
            inspection_id: task_id,
            template_id: desc.template_id.as_i32(),
            reqs: vec![],
        };

        spawn_local(async move {
            match crate::api::client::post::<_, WrapperResponse<bool>>(endpoint, &req).await {
                Ok(_) => {
                    crate::components::toast::toast_success("操作已成功执行！");
                    set_show_action_modal.set(false);
                    task_resource.refetch();
                }
                Err(e) => {
                    crate::components::toast::toast_error(format!("操作失败: {}", e));
                }
            }
        });
    };

    // 表格列定义
    let desc_table = desc.clone();
    let columns = vec![
        TableColumn::new("处罚编号".to_string(), |t: InspectionTask| {
            t.inspection_no.or(t.audit_no).unwrap_or_default()
        }),
        TableColumn::new("稽查对象/名称".to_string(), |t: InspectionTask| {
            t.inspection_name.unwrap_or_default()
        }),
        TableColumn::new("下达/指派时间".to_string(), |t: InspectionTask| {
            t.assign_time.unwrap_or_else(|| "-".to_string())
        }),
        TableColumn::new("操作".to_string(), move |t: InspectionTask| {
            let task = t.clone();
            let action_text = desc_table.action_label;
            let supports_doc = desc_table.supports_doc_editor;
            view! {
                <div class="table-actions">
                    <button 
                        class="btn btn-primary btn-sm"
                        on:click=move |_| {
                            set_selected_task.set(Some(task.clone()));
                            set_show_action_modal.set(true);
                        }
                    >
                        {action_text}
                    </button>
                    {if supports_doc {
                        let task_doc = t.clone();
                        view! {
                            <button 
                                class="btn btn-secondary btn-sm"
                                on:click=move |_| {
                                    set_selected_task.set(Some(task_doc.clone()));
                                    set_show_doc_editor.set(true);
                                }
                            >
                                "法定文书"
                            </button>
                        }.into_view()
                    } else {
                        view! { <span></span> }.into_view()
                    }}
                </div>
            }
        }),
    ];

    let (b1, b2, b3) = desc.breadcrumb;

    view! {
        <div class="page-container">
            <header class="page-header">
                <div class="breadcrumb">
                    <span>{b1}</span> " / " <span>{b2}</span> " / " <span class="active">{b3}</span>
                </div>
                <h2>{desc.title}</h2>
            </header>

            <div class="filter-bar" style="display: flex; gap: 12px; margin-bottom: 16px; background: #fff; padding: 12px; border-radius: 6px; border: 1px solid #e2e8f0;">
                <input 
                    type="text" 
                    placeholder="输入编号检索..." 
                    class="rich-input"
                    style="max-width: 200px;"
                    prop:value=filter_no
                    on:input=move |ev| set_filter_no.set(event_target_value(&ev))
                />
                <input 
                    type="text" 
                    placeholder="输入对象名称检索..." 
                    class="rich-input"
                    style="max-width: 240px;"
                    prop:value=filter_name
                    on:input=move |ev| set_filter_name.set(event_target_value(&ev))
                />
                <button class="btn btn-primary btn-sm" on:click=move |_| set_page_num.set(1)>"查询"</button>
                <button class="btn btn-secondary btn-sm" on:click=move |_| {
                    set_filter_no.set(String::new());
                    set_filter_name.set(String::new());
                    set_page_num.set(1);
                }>"重置"</button>
            </div>

            <div class="view-container">
                <DataTable data=cases() columns=columns />
            </div>

            <Modal 
                show=show_action_modal 
                on_close=Callback::new(move |_| set_show_action_modal.set(false))
                title=desc.modal_title.to_string()
            >
                <div class="stage-action-form" style="display: flex; flex-direction: column; gap: 16px; padding: 8px 0;">
                    <div style="font-size: 13px; color: #475569; line-height: 1.6;">
                        {format!("正在办理【{}】。请核对案件记录并确认后续程序动作。", desc.title)}
                    </div>

                    {if desc.supports_compulsory_measure {
                        view! {
                            <div class="form-item" style="display: flex; align-items: center; gap: 8px;">
                                <label style="font-size: 13px; font-weight: 600; color: #334155;">"行政强制措施："</label>
                                <label class="radio-label" style="display: flex; align-items: center; gap: 4px; font-size: 13px; cursor: pointer;">
                                    <input 
                                        type="checkbox" 
                                        prop:checked=compulsory_measure
                                        on:change=move |ev| set_compulsory_measure.set(event_target_checked(&ev))
                                    />
                                    "是否采取行政强制措施"
                                </label>
                            </div>
                        }.into_view()
                    } else {
                        view! { <div></div> }.into_view()
                    }}

                    {if desc.supports_audit_conclusion {
                        view! {
                            <div class="form-item" style="display: flex; flex-direction: column; gap: 6px;">
                                <label style="font-size: 13px; font-weight: 600; color: #334155;">"审核结论："</label>
                                <div style="display: flex; gap: 16px;">
                                    <label style="cursor: pointer; font-size: 13px;"><input type="radio" name="conclusion" value="1" checked on:change=move |_| set_audit_conclusion.set(1) /> " 通过"</label>
                                    <label style="cursor: pointer; font-size: 13px;"><input type="radio" name="conclusion" value="2" on:change=move |_| set_audit_conclusion.set(2) /> " 退回补充调查"</label>
                                    <label style="cursor: pointer; font-size: 13px;"><input type="radio" name="conclusion" value="3" on:change=move |_| set_audit_conclusion.set(3) /> " 不予行政处罚"</label>
                                </div>
                            </div>
                        }.into_view()
                    } else {
                        view! { <div></div> }.into_view()
                    }}

                    <div class="form-item" style="display: flex; flex-direction: column; gap: 6px;">
                        <label style="font-size: 13px; font-weight: 600; color: #334155;">"经办意见与说明："</label>
                        <textarea 
                            class="rich-textarea" 
                            style="width: 100%; min-height: 80px; padding: 8px; border: 1px solid #cbd5e1; border-radius: 4px;"
                            placeholder="请输入经办意见或法定记录..."
                            prop:value=opinion_text
                            on:input=move |ev| set_opinion_text.set(event_target_value(&ev))
                        ></textarea>
                    </div>

                    <div class="modal-actions" style="display: flex; justify-content: flex-end; gap: 12px; margin-top: 8px;">
                        {if let Some(_sec_btn) = desc.secondary_endpoint {
                            let label = if stage == PunishmentStageKind::Filing { "不予立案" } else { "中止/终止" };
                            view! {
                                <button class="btn btn-secondary" on:click=handle_secondary_submit>{label}</button>
                            }.into_view()
                        } else {
                            view! { <span></span> }.into_view()
                        }}
                        <button class="btn btn-primary" on:click=handle_primary_submit>"确认并提交"</button>
                    </div>
                </div>
            </Modal>

            {if desc.supports_doc_editor {
                let note_cat = desc.action_label.to_string();
                view! {
                    <Modal 
                        show=show_doc_editor 
                        on_close=Callback::new(move |_| set_show_doc_editor.set(false))
                        title=format!("{} - 环节法定文书录入", desc.title)
                    >
                        <div style="padding: 12px 0;">
                            {move || selected_task.get().map(|t| {
                                let task_id = t.id.unwrap_or(0);
                                let note_cat_clone = note_cat.clone();
                                view! {
                                    <TemplateEditor 
                                        inspection_id=task_id 
                                        note_category=note_cat_clone
                                        on_save=Callback::new(move |saved_reqs| {
                                            set_reqs_data.set(saved_reqs);
                                            set_show_doc_editor.set(false);
                                            crate::components::toast::toast_success("法定文书暂存完成！");
                                        })
                                    />
                                }
                            })}
                        </div>
                    </Modal>
                }.into_view()
            } else {
                view! { <div></div> }.into_view()
            }}
        </div>
    }
}
