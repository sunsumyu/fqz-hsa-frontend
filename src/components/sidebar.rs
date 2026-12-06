use leptos::*;
use leptos_router::*;

#[component]
pub fn Sidebar() -> impl IntoView {
    let (collapsed, set_collapsed) = create_signal(false);

    view! {
        <aside class="sidebar" class:collapsed=move || collapsed.get()>
            <div class="sidebar-logo">
                <div class="sidebar-logo-text">
                    "全生命周期"<span>"稽核平台"</span>
                </div>
                <button
                    type="button"
                    class="sidebar-collapse-btn"
                    title=move || if collapsed.get() { "展开侧边栏" } else { "收起侧边栏" }
                    on:click=move |_| set_collapsed.update(|v| *v = !*v)
                >
                    {move || if collapsed.get() { "»" } else { "«" }}
                </button>
            </div>
            <crate::components::tenant_selector::TenantSelector />
            <nav class="menu-list">
                <div class="menu-group">
                    <div class="group-title">"指挥中枢"</div>
                    <A href="/portal" class="menu-item" active_class="active">
                        <i class="el-icon-monitor"></i> "审计指挥门户"
                    </A>
                </div>
                <div class="menu-group">
                    <div class="group-title">"智能辅助"</div>
                    <A href="/agent" class="menu-item" active_class="active">
                        <i class="el-icon-cpu"></i> "智能稽核助手"
                    </A>
                    // 暂时隐藏法律辩护智能体菜单入口
                    /*
                    <A href="/legal" class="menu-item" active_class="active">
                        <i class="el-icon-s-check"></i> "⚖️ 法律辩护智能体"
                    </A>
                    */
                    <A href="/palace" class="menu-item" active_class="active">
                        <i class="el-icon-location"></i> "记忆宫殿 (3D)"
                    </A>
                </div>
                <div class="menu-group">
                    <div class="group-title">"算力与治理"</div>
                    <A href="/endpoint-management" class="menu-item" active_class="active">
                        <i class="el-icon-cpu"></i> "算力监控"
                    </A>
                    <A href="/token-governance" class="menu-item" active_class="active">
                        <i class="el-icon-money"></i> "成本治理"
                    </A>
                    <A href="/memory-health" class="menu-item" active_class="active">
                        <i class="el-icon-headset"></i> "记忆中枢"
                    </A>
                    <A href="/prompts-manager" class="menu-item" active_class="active">
                        <i class="el-icon-edit-outline"></i> "提示词管理"
                    </A>
                    <A href="/audit-dashboard" class="menu-item" active_class="active">
                        <i class="el-icon-pie-chart"></i> "性能监控"
                    </A>
                    <A href="/audit-history" class="menu-item" active_class="active">
                        <i class="el-icon-time"></i> "审计历史"
                    </A>
                </div>
                <div class="menu-group">
                    <div class="group-title">"数据中心"</div>
                    <A href="/" exact=true class="menu-item" active_class="active">
                        <i class="el-icon-pie-chart"></i> "数据统计分析"
                    </A>
                </div>

                <div class="menu-group">
                    <div class="group-title">"稽查业务"</div>
                    <A href="/clue-audit" class="menu-item" active_class="active">
                        <i class="el-icon-search"></i> "线索稽核"
                    </A>
                    <A href="/audit-query" class="menu-item" active_class="active">
                        <i class="el-icon-view"></i> "稽查进度查询"
                    </A>
                    <A href="/case-library" class="menu-item" active_class="active">
                        <i class="el-icon-discover"></i> "典型案例查询"
                    </A>
                    <A href="/confirm-finish" class="menu-item" active_class="active">
                        <i class="el-icon-circle-check"></i> "关口办结确认"
                    </A>
                </div>

                <div class="menu-group">
                    <div class="group-title">"任务管理"</div>
                    <A href="/clue-audit" class="menu-item" active_class="active">
                        <i class="el-icon-s-check"></i> "任务审核 (预检)"
                    </A>
                </div>

                <div class="menu-group">
                    <div class="group-title">"立案管理"</div>
                    <A href="/punish-filing" class="menu-item" active_class="active">
                        <i class="el-icon-folder"></i> "待立案"
                    </A>
                    <A href="/punish-investigation" class="menu-item" active_class="active">
                        <i class="el-icon-search"></i> "调查中"
                    </A>
                    <A href="/punish-legal" class="menu-item" active_class="active">
                        <i class="el-icon-coordinate"></i> "法制审核中"
                    </A>
                    <A href="/punish-notice" class="menu-item" active_class="active">
                        <i class="el-icon-bell"></i> "待通告"
                    </A>
                </div>

                <div class="menu-group">
                    <div class="group-title">"处分执行"</div>
                    <A href="/punish-decision" class="menu-item" active_class="active">
                        <i class="el-icon-circle-check"></i> "待决定"
                    </A>
                    <A href="/punish-execution" class="menu-item" active_class="active">
                        <i class="el-icon-truck"></i> "案件处罚执行"
                    </A>
                </div>

                <div class="menu-group">
                    <div class="group-title">"权利保障与移送"</div>
                    <A href="/punish-hearing" class="menu-item" active_class="active">
                        <i class="el-icon-phone-outline"></i> "听证程序处理"
                    </A>
                    <A href="/punish-appeal" class="menu-item" active_class="active">
                        <i class="el-icon-guide"></i> "复议与诉讼"
                    </A>
                    <A href="/punish-transfer" class="menu-item" active_class="active">
                        <i class="el-icon-share"></i> "刑事案件移送"
                    </A>
                </div>

                <div class="menu-group">
                    <div class="group-title">"综合管理"</div>
                    <A href="/ledger" class="menu-item" active_class="active">
                        <i class="el-icon-notebook-1"></i> "数据台账汇总"
                    </A>
                </div>

            </nav>
        </aside>
    }
}

