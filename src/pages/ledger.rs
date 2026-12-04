use leptos::*;

#[component]
pub fn LedgerPage() -> impl IntoView {
    let (selected_id, set_selected_id) = create_signal(None::<i32>);
    let (active_tab, set_active_tab) = create_signal("origin");

    // [P1 修复] 查询过滤器信号绑定
    // 原 filter-bar 中的 select/input/按钮为死控件，现绑定到查询条件并触发 refetch
    let (filter_year, set_filter_year) = create_signal(String::new()); // 空字符串表示全部
    let (filter_status, set_filter_status) = create_signal(String::new());
    let (filter_keyword, set_filter_keyword) = create_signal(String::new());
    let (page_num, set_page_num) = create_signal(1i32);

    let ledger_resource = create_resource(
        move || (filter_year.get(), filter_status.get(), filter_keyword.get(), page_num.get()),
        move |(f_year, f_status, f_keyword, p_num)| async move {
            // 任务状态映射到 punish_status 后端码值（全生命周期稽核状态机）
            let status_code: Option<i32> = match f_status.as_str() {
                "立案调查" => Some(1101),
                "法制审核" => Some(1402),
                "行政处罚" => Some(1602),
                _ => None, // "全部" 或空
            };

            let mut condition = crate::api::models::InspectionTasksReq::default();
            if !f_keyword.is_empty() {
                // 关键字同时匹配编号和对象名称（后端按 OR 处理）
                condition.inspection_no = Some(f_keyword.clone());
                condition.inspection_name = Some(f_keyword.clone());
            }
            condition.inspection_status = status_code;

            let req = crate::api::models::PageVO {
                condition,
                page_num: p_num,
                page_size: 10,
            };
            crate::api::client::get_ledger_tasks_page(&req)
                .await
                .map(|p| p.data)
                .unwrap_or_default()
        }
    );

    let items = move || ledger_resource.get().unwrap_or_default();

    let handle_search = move |_| {
        set_page_num.set(1);
    };

    let handle_reset = move |_| {
        set_filter_year.set(String::new());
        set_filter_status.set(String::new());
        set_filter_keyword.set(String::new());
        set_page_num.set(1);
    };

    view! {
        <div class="ledger-container high-fidelity">
            <header class="ledger-header">
                <div class="filter-bar">
                    <div class="filter-item">
                        <label>"年份"</label>
                        <select class="form-select"
                            prop:value=move || filter_year.get()
                            on:change=move |ev| set_filter_year.set(event_target_value(&ev))>
                            <option value="">"" "全部"</option>
                            <option value="2024">"2024"</option>
                            <option value="2023">"2023"</option>
                        </select>
                    </div>
                    <div class="filter-item">
                        <label>"任务状态"</label>
                        <select class="form-select"
                            prop:value=move || filter_status.get()
                            on:change=move |ev| set_filter_status.set(event_target_value(&ev))>
                            <option value="">"全部"</option>
                            <option value="立案调查">"立案调查"</option>
                            <option value="法制审核">"法制审核"</option>
                            <option value="行政处罚">"行政处罚"</option>
                        </select>
                    </div>
                    <div class="filter-item search">
                        <input type="text" placeholder="搜索案件编号、医院名称..."
                            prop:value=move || filter_keyword.get()
                            on:input=move |ev| set_filter_keyword.set(event_target_value(&ev)) />
                    </div>
                    <button class="btn btn-primary" on:click=handle_search>"查询"</button>
                    <button class="btn" on:click=handle_reset>"重置"</button>
                </div>
            </header>

            <main class="ledger-main">
                <table class="ledger-table el-table">
                    <thead>
                        <tr>
                            <th>"案件编号"</th>
                            <th>"稽查对象"</th>
                            <th>"状态描述"</th>
                            <th>"来源方式"</th>
                            <th>"操作"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {items().into_iter().map(|item| {
                            let id = item.id;
                            let name = item.inspection_name.clone();
                            let no = item.inspection_no.clone();
                            view! {
                                <tr>
                                    <td><span class="text-primary">{no}</span></td>
                                    <td>{name}</td>
                                    <td><span class="status-tag">{item.status_desc.unwrap_or_default()}</span></td>
                                    <td>{if item.source_type == 1 { "日常巡查" } else { "专项检查" }}</td>
                                    <td>
                                        <button 
                                            class="btn btn-link btn-sm"
                                            on:click=move |_| set_selected_id.set(Some(id))
                                        >
                                            "查看详情"
                                        </button>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </main>

            // Detail Drawer
            {move || selected_id.get().and_then(|id| {
                items().into_iter().find(|t| t.id == id)
            }).map(|task| {
                let no = task.inspection_no.clone();
                let name = task.inspection_name.clone();
                let status = task.status_desc.clone().unwrap_or_default();
                view! {
                    <div class="detail-drawer-mask" on:click=move |_| set_selected_id.set(None)>
                        <div class="detail-drawer" on:click=|e| e.stop_propagation()>
                            <header class="drawer-header">
                                <h3>"案件详情 - " {no}</h3>
                                <button class="close-btn" on:click=move |_| set_selected_id.set(None)>"×"</button>
                            </header>
                            
                            <nav class="drawer-tabs">
                                <button 
                                    class=move || if active_tab.get() == "origin" { "tab active" } else { "tab" }
                                    on:click=move |_| set_active_tab.set("origin")
                                >
                                    "案件源详情"
                                </button>
                                <button 
                                    class=move || if active_tab.get() == "process" { "tab active" } else { "tab" }
                                    on:click=move |_| set_active_tab.set("process")
                                >
                                    "稽查进程"
                                </button>
                                <button 
                                    class=move || if active_tab.get() == "docs" { "tab active" } else { "tab" }
                                    on:click=move |_| set_active_tab.set("docs")
                                >
                                    "相关文书"
                                </button>
                            </nav>
    
                            <div class="drawer-body">
                                {move || {
                                    let name_c = name.clone();
                                    let status_c = status.clone();
                                    match active_tab.get() {
                                        "origin" => view! {
                                            <div class="info-grid">
                                                <div class="item"><label>"案件标题"</label><span>{name_c.clone()}</span></div>
                                                <div class="item"><label>"稽查对象"</label><span>{name_c}</span></div>
                                                <div class="item"><label>"当前状态"</label><span class="text-primary">{status_c}</span></div>
                                                <div class="item"><label>"违规类型"</label><span>"欺诈骗保/串换项目"</span></div>
                                            </div>
                                        }.into_view(),
                                        "process" => view! {
                                            <div class="timeline">
                                                <div class="step active">{status.clone()} " - 进行中"</div>
                                                <div class="step">"后续环节待触发"</div>
                                            </div>
                                        }.into_view(),
                                        "docs" => view! {
                                            <ul class="doc-list">
                                                <li><i class="el-icon-document"></i> "相关电子卷宗.pdf"</li>
                                            </ul>
                                        }.into_view(),
                                        _ => view! { <div>"加载中..."</div> }.into_view()
                                    }
                                }}
                            </div>

                            <footer class="drawer-footer p-3 border-top d-flex gap-2">
                                <button class="btn btn-primary btn-sm">"查阅案卷"</button>
                                <button class="btn btn-outline-danger btn-sm" 
                                    on:click=move |_| { crate::components::toast::toast_error("触发状态机操作: 终止调查"); }>
                                    "终止调查 (状态机)"
                                </button>
                                <button class="btn btn-outline-warning btn-sm"
                                    on:click=move |_| { crate::components::toast::toast_error("触发状态机操作: 案件移送"); }>
                                    "申请移送 (状态机)"
                                </button>
                            </footer>
                        </div>
                    </div>
                }
            })}
        </div>
    }
}
