use leptos::*;
use leptos_router::*;
use crate::pages::dashboard::DashboardPage;
use crate::pages::clue_audit::ClueAuditPage;
use crate::pages::audit_query::AuditQueryPage;
use crate::pages::confirm_finish::ConfirmFinishPage;
use crate::pages::punish_filing::PunishFilingPage;
use crate::pages::punish_investigation::PunishInvestigationPage;
use crate::pages::punish_decision::PunishDecisionPage;
use crate::pages::punish_execution::PunishExecutionPage;
use crate::pages::punish_legal::PunishLegalPage;
use crate::pages::punish_notice::PunishNoticePage;
use crate::pages::ledger::LedgerPage;
use crate::pages::case_library::CaseLibraryPage;
use crate::pages::punish_hearing::PunishHearingPage;
use crate::pages::punish_appeal::PunishAppealPage;
use crate::pages::punish_transfer::PunishTransferPage;
use crate::pages::agent::AgentPage;
use crate::pages::legal::LegalPage;
use crate::pages::palace::PalacePage;
use crate::pages::memory_auditor::MemoryAuditorPage;
use crate::pages::portal::PortalPage;
use crate::pages::endpoint_management::EndpointManagementPage;
use crate::pages::token_governance::TokenGovernancePage;
use crate::pages::memory_health::MemoryHealthPage;
use crate::pages::prompts_manager::PromptsManagerPage;
use crate::pages::audit_dashboard::AuditDashboardPage;
use crate::pages::audit_history::AuditHistoryPage;
use crate::components::sidebar::Sidebar;
use crate::components::template_editor::TemplateEditor;
use crate::components::tenant_selector::{TenantSelector, TenantContext, get_initial_tenant};
use crate::components::toast::ToastProvider;
use wasm_bindgen::prelude::*;
use web_sys::{window, EventTarget};

#[component]
pub fn App() -> impl IntoView {
    let (disable_security_mask, set_disable_security_mask) = create_signal(false);
    provide_context((disable_security_mask, set_disable_security_mask));

    // [V182.0] 窗口失焦时禁用 backdrop-filter，解决截图工具导致页面变白的问题
    // 截图工具（Win+Shift+S、Snipaste 等）触发 window blur 事件时，
    // GPU 合成的 backdrop-filter 效果可能无法正确渲染，导致页面显示空白
    create_effect(move |_| {
        #[cfg(target_arch = "wasm32")]
        {
            let win = window().expect("window should exist");

            // 监听窗口失焦事件
            let blur_callback = Closure::<dyn Fn()>::new(move || {
                set_disable_security_mask.set(true);
            });

            // 监听窗口聚焦事件
            let focus_callback = Closure::<dyn Fn()>::new(move || {
                set_disable_security_mask.set(false);
            });

            // 注册事件监听
            let _ = win.add_event_listener_with_callback("blur", blur_callback.as_ref().unchecked_ref());
            let _ = win.add_event_listener_with_callback("focus", focus_callback.as_ref().unchecked_ref());

            // 泄漏闭包以保持事件监听器有效（组件生命周期内）
            blur_callback.forget();
            focus_callback.forget();
        }

        // 初始返回值
        ()
    });

    // [V182.1] 全局效果：当 disable_security_mask 变化时，禁用所有 backdrop-filter
    // 包括：body 添加 no-security-mask 类 + 直接清除内联 style 中的 backdrop-filter
    // 内联 style 的优先级高于 CSS 类选择器，必须用 JS 直接操作
    create_effect(move |_| {
        let is_disabled = disable_security_mask.get();
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(doc) = window().expect("window should exist").document() {
                // 1. 切换 body class（覆盖 CSS 文件中的 backdrop-filter）
                if let Some(body) = doc.body() {
                    if is_disabled {
                        let _ = body.class_list().add_1("no-security-mask");
                    } else {
                        let _ = body.class_list().remove_1("no-security-mask");
                    }
                }
                // 2. 清除/恢复内联 style 中的 backdrop-filter
                // 内联 style 优先级高于 CSS 类，必须直接操作 DOM
                let js_code = if is_disabled {
                    r#"
                    document.querySelectorAll('[style*="backdrop-filter"]').forEach(function(el) {
                        if (!el._savedBackdropFilter) {
                            el._savedBackdropFilter = el.style.backdropFilter || el.style.webkitBackdropFilter || '';
                        }
                        el.style.backdropFilter = 'none';
                        el.style.webkitBackdropFilter = 'none';
                    });
                    "#
                } else {
                    r#"
                    document.querySelectorAll('[style*="backdrop-filter"]').forEach(function(el) {
                        if (el._savedBackdropFilter) {
                            el.style.backdropFilter = el._savedBackdropFilter;
                            el.style.webkitBackdropFilter = el._savedBackdropFilter;
                            delete el._savedBackdropFilter;
                        }
                    });
                    "#
                };
                let _ = js_sys::eval(js_code);
            }
        }
    });

    // [V181.0] 多租户状态管理
    let (tenant_id, set_tenant_id) = create_signal(get_initial_tenant());
    provide_context(TenantContext { tenant_id, set_tenant_id });

    view! {
        <ToastProvider>
            <Router>
                <div class="app-layout">
                    <Sidebar />
                    <main class="content-main">
                        <div class="view-container">
                            <Routes>
                                <Route path="" view=DashboardPage/>
                                <Route path="/clue-audit" view=ClueAuditPage/>
                                <Route path="/audit-query" view=AuditQueryPage/>
                                <Route path="/confirm-finish" view=ConfirmFinishPage/>
                                <Route path="/punish-filing" view=PunishFilingPage/>
                                <Route path="/punish-investigation" view=PunishInvestigationPage/>
                                <Route path="/punish-legal" view=PunishLegalPage/>
                                <Route path="/punish-notice" view=PunishNoticePage/>
                                <Route path="/punish-decision" view=PunishDecisionPage/>
                                <Route path="/punish-execution" view=PunishExecutionPage/>
                                <Route path="/ledger" view=LedgerPage/>
                                <Route path="/case-library" view=CaseLibraryPage/>
                                <Route path="/punish-hearing" view=PunishHearingPage/>
                                <Route path="/punish-appeal" view=PunishAppealPage/>
                                <Route path="/punish-transfer" view=PunishTransferPage/>
                                <Route path="/agent" view=AgentPage/>
                                <Route path="/legal" view=LegalPage/>
                                <Route path="/palace" view=PalacePage/>
                                <Route path="/memory-auditor" view=MemoryAuditorPage/>
                                <Route path="/portal" view=PortalPage/>
                                <Route path="/endpoint-management" view=EndpointManagementPage/>
                                <Route path="/token-governance" view=TokenGovernancePage/>
                                <Route path="/memory-health" view=MemoryHealthPage/>
                                <Route path="/prompts-manager" view=PromptsManagerPage/>
                                <Route path="/audit-dashboard" view=AuditDashboardPage/>
                                <Route path="/audit-history" view=AuditHistoryPage/>
                                <Route path="/document-edit/:id" view=AuditPage/>
                                <Route path="/*any" view=NotFound/>
                            </Routes>
                        </div>
                    </main>
                </div>
            </Router>
        </ToastProvider>
    }
}



#[component]
fn HomePage() -> impl IntoView {
    view! {
        <div class="home-hero">
            <h1>"全生命周期稽核平台"</h1>
            <p>"欢迎使用反欺诈医保监管平台 - 稽查子系统"</p>
        </div>
    }
}

#[component]
fn AuditPage() -> impl IntoView {
    view! {
        <div class="page-container" style="padding: 0;">
            <TemplateEditor 
                inspection_id=1001 
                note_category="FILINGCASE_TO_INQUIRING".to_string() 
            />
        </div>
    }
}
#[component]
fn NotFound() -> impl IntoView {
    view! {
        <div class="not-found">
            <h1>"404 - 页面未找到"</h1>
            <p>"抱歉，您访问的页面不存在。"</p>
            <A href="/">"返回首页"</A>
        </div>
    }
}
