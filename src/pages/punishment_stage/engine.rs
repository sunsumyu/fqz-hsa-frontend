use crate::api::constants::{PunishStatus, TemplateId};
use serde::{Deserialize, Serialize};

/// 行政处罚环节种类枚举 (Punishment Stage Kind)
/// 严格对应法定 10 个业务流转环节
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PunishmentStageKind {
    /// 1. 立案审批
    Filing,
    /// 2. 调查取证
    Investigation,
    /// 3. 重大案件法制审核
    LegalReview,
    /// 4. 事先告知确认
    Notice,
    /// 5. 听证程序处理
    Hearing,
    /// 6. 处罚决定下达与复核
    Decision,
    /// 7. 处罚执行跟踪
    Execution,
    /// 8. 行政复议与诉讼
    Appeal,
    /// 9. 案件移送与移交
    Transfer,
    /// 10. 结案归档确认
    ConfirmFinish,
}

/// 环节描述符 (Stage Descriptor)
/// 声明式定义各个行政处罚环节的领域元数据与状态机接缝
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StageDescriptor {
    pub kind: PunishmentStageKind,
    pub title: &'static str,
    pub breadcrumb: (&'static str, &'static str, &'static str),
    pub status_code: Option<i32>,
    pub template_id: TemplateId,
    pub action_label: &'static str,
    pub modal_title: &'static str,
    pub submit_endpoint: &'static str,
    pub secondary_endpoint: Option<&'static str>,
    pub supports_doc_editor: bool,
    pub supports_compulsory_measure: bool,
    pub supports_audit_conclusion: bool,
    pub next_route: Option<&'static str>,
}

impl StageDescriptor {
    pub fn for_stage(stage: PunishmentStageKind) -> Self {
        match stage {
            PunishmentStageKind::Filing => Self {
                kind: stage,
                title: "行政处罚立案审批",
                breadcrumb: ("首页", "立案管理", "立案审批"),
                status_code: Some(PunishStatus::WaitFiling as i32), // 1000
                template_id: TemplateId::Filing,
                action_label: "立案审批",
                modal_title: "立案审批办理",
                submit_endpoint: "/taskpunish/pass",
                secondary_endpoint: Some("/taskpunish/nopass"),
                supports_doc_editor: false,
                supports_compulsory_measure: true,
                supports_audit_conclusion: false,
                next_route: Some("/punish-investigation"),
            },
            PunishmentStageKind::Investigation => Self {
                kind: stage,
                title: "行政处罚调查取证登记",
                breadcrumb: ("首页", "调查取证", "调查登记"),
                status_code: Some(PunishStatus::Investigation as i32), // 1100
                template_id: TemplateId::Investigation,
                action_label: "调查取证登记",
                modal_title: "调查取证事项登记",
                submit_endpoint: "/taskpunish/inquire",
                secondary_endpoint: Some("/taskpunish/stopinquiry"),
                supports_doc_editor: true,
                supports_compulsory_measure: true,
                supports_audit_conclusion: false,
                next_route: Some("/punish-legal"),
            },
            PunishmentStageKind::LegalReview => Self {
                kind: stage,
                title: "行政处罚重大案件法制审核",
                breadcrumb: ("首页", "法制审核", "审核处理"),
                status_code: Some(PunishStatus::LegalReview as i32), // 1200
                template_id: TemplateId::LegalReview,
                action_label: "法制审核",
                modal_title: "法制审核意见登记",
                submit_endpoint: "/taskpunish/legal/review",
                secondary_endpoint: None,
                supports_doc_editor: true,
                supports_compulsory_measure: false,
                supports_audit_conclusion: true,
                next_route: Some("/punish-notice"),
            },
            PunishmentStageKind::Notice => Self {
                kind: stage,
                title: "行政处罚事先告知确认",
                breadcrumb: ("首页", "权利保障", "事先告知"),
                status_code: Some(PunishStatus::WaitNotification as i32), // 1300
                template_id: TemplateId::Notice,
                action_label: "告知确认",
                modal_title: "事先告知送达确认",
                submit_endpoint: "/taskpunish/notice",
                secondary_endpoint: None,
                supports_doc_editor: true,
                supports_compulsory_measure: false,
                supports_audit_conclusion: false,
                next_route: Some("/punish-decision"),
            },
            PunishmentStageKind::Hearing => Self {
                kind: stage,
                title: "行政处罚听证程序处理",
                breadcrumb: ("首页", "权利保障", "听证程序"),
                status_code: Some(PunishStatus::Hearing as i32), // 1305
                template_id: TemplateId::Hearing,
                action_label: "听证记录",
                modal_title: "听证记录登记",
                submit_endpoint: "/taskpunish/hearing",
                secondary_endpoint: None,
                supports_doc_editor: false,
                supports_compulsory_measure: false,
                supports_audit_conclusion: false,
                next_route: None,
            },
            PunishmentStageKind::Decision => Self {
                kind: stage,
                title: "行政处罚决定书下达与复核",
                breadcrumb: ("首页", "决定执行", "处罚决定"),
                status_code: Some(PunishStatus::Decision as i32), // 1400
                template_id: TemplateId::Decision,
                action_label: "决定书确认",
                modal_title: "处罚决定书送达与复核",
                submit_endpoint: "/taskpunish/recheck",
                secondary_endpoint: None,
                supports_doc_editor: true,
                supports_compulsory_measure: false,
                supports_audit_conclusion: false,
                next_route: Some("/punish-execution"),
            },
            PunishmentStageKind::Execution => Self {
                kind: stage,
                title: "行政处罚执行结果跟踪",
                breadcrumb: ("首页", "决定执行", "处罚执行"),
                status_code: Some(PunishStatus::Execution as i32), // 1500
                template_id: TemplateId::Execution,
                action_label: "执行确认",
                modal_title: "行政处罚执行结果登记",
                submit_endpoint: "/taskpunish/execution",
                secondary_endpoint: None,
                supports_doc_editor: true,
                supports_compulsory_measure: false,
                supports_audit_conclusion: false,
                next_route: Some("/confirm-finish"),
            },
            PunishmentStageKind::Appeal => Self {
                kind: stage,
                title: "行政复议与诉讼管理",
                breadcrumb: ("首页", "救济程序", "复议诉讼"),
                status_code: Some(PunishStatus::Decision as i32), // 1400
                template_id: TemplateId::AdministrativeAppeal,
                action_label: "复议登记",
                modal_title: "行政复议与诉讼登记",
                submit_endpoint: "/taskpunish/appeal",
                secondary_endpoint: None,
                supports_doc_editor: false,
                supports_compulsory_measure: false,
                supports_audit_conclusion: false,
                next_route: None,
            },
            PunishmentStageKind::Transfer => Self {
                kind: stage,
                title: "案件移送与司法移交",
                breadcrumb: ("首页", "案件移送", "移送处理"),
                status_code: None, // 移送支持全状态检索
                template_id: TemplateId::CriminalTransfer,
                action_label: "移送处理",
                modal_title: "案件司法移送审批",
                submit_endpoint: "/taskpunish/transfer",
                secondary_endpoint: None,
                supports_doc_editor: false,
                supports_compulsory_measure: false,
                supports_audit_conclusion: false,
                next_route: None,
            },
            PunishmentStageKind::ConfirmFinish => Self {
                kind: stage,
                title: "行政处罚结案确认归档",
                breadcrumb: ("首页", "结案管理", "结案确认"),
                status_code: Some(PunishStatus::WaitClose as i32), // 1700
                template_id: TemplateId::Completion,
                action_label: "结案确认",
                modal_title: "稽查结案审批与档案封存",
                submit_endpoint: "/taskpunish/case/feedback",
                secondary_endpoint: None,
                supports_doc_editor: false,
                supports_compulsory_measure: false,
                supports_audit_conclusion: false,
                next_route: Some("/ledger"),
            },
        }
    }
}

/// 状态机工作流引擎 (Stage Workflow Engine)
/// 纯 Rust 实现，脱离 Web/DOM 容器，支持无头极速测试
pub struct StageWorkflowEngine;

impl StageWorkflowEngine {
    /// 校验环节流转前置契约
    pub fn validate_transition(stage: PunishmentStageKind, task_id: i32) -> Result<(), &'static str> {
        if task_id <= 0 {
            return Err("无效的任务ID，请在台账重新选择任务");
        }
        let desc = StageDescriptor::for_stage(stage);
        if desc.submit_endpoint.is_empty() {
            return Err("未配置环节提交端点");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_stages_have_valid_descriptors() {
        let all_stages = [
            PunishmentStageKind::Filing,
            PunishmentStageKind::Investigation,
            PunishmentStageKind::LegalReview,
            PunishmentStageKind::Notice,
            PunishmentStageKind::Hearing,
            PunishmentStageKind::Decision,
            PunishmentStageKind::Execution,
            PunishmentStageKind::Appeal,
            PunishmentStageKind::Transfer,
            PunishmentStageKind::ConfirmFinish,
        ];

        for stage in all_stages {
            let desc = StageDescriptor::for_stage(stage);
            assert_eq!(desc.kind, stage);
            assert!(!desc.title.is_empty());
            assert!(!desc.submit_endpoint.is_empty());
            assert!(desc.template_id.as_i32() > 0);
        }
    }

    #[test]
    fn test_transition_validation_rejects_invalid_task_id() {
        let res = StageWorkflowEngine::validate_transition(PunishmentStageKind::Filing, 0);
        assert!(res.is_err());
        assert_eq!(res.unwrap_err(), "无效的任务ID，请在台账重新选择任务");

        let res_negative = StageWorkflowEngine::validate_transition(PunishmentStageKind::Investigation, -1);
        assert!(res_negative.is_err());

        let res_ok = StageWorkflowEngine::validate_transition(PunishmentStageKind::Hearing, 42);
        assert!(res_ok.is_ok());
    }

    #[test]
    fn test_descriptor_action_and_next_routes() {
        let filing = StageDescriptor::for_stage(PunishmentStageKind::Filing);
        assert_eq!(filing.next_route, Some("/punish-investigation"));
        assert!(filing.supports_compulsory_measure);

        let investigation = StageDescriptor::for_stage(PunishmentStageKind::Investigation);
        assert_eq!(investigation.next_route, Some("/punish-legal"));
        assert!(investigation.supports_doc_editor);

        let finish = StageDescriptor::for_stage(PunishmentStageKind::ConfirmFinish);
        assert_eq!(finish.next_route, Some("/ledger"));
    }
}
