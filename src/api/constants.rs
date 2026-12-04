use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PunishStatus {
    /// 待立案 (Wait Filing)
    WaitFiling = 1000,
    /// 呈批中 (Approval in Progress)
    ApprovalInProgress = 1001,
    /// 调查中 (Investigation)
    Investigation = 1100,
    /// 强制执行中 (Forceful Execution)
    ForcefulExecution = 1105,
    /// 中止调查 (Suspended)
    Suspended = 1110,
    /// 终止调查 (Terminated)
    Terminated = 1120,
    /// 法制审核中 (Legal Review)
    LegalReview = 1200,
    /// 待告知 (Wait Notification)
    WaitNotification = 1300,
    /// 听证/申辩中 (Hearing/Appeal)
    Hearing = 1305,
    /// 处罚决定 (Decision)
    Decision = 1400,
    /// 处罚执行 (Execution)
    Execution = 1500,
    /// 结案 (Closed)
    Closed = 1600,
    /// 待结案 (Wait Close)
    WaitClose = 1700,
    /// 待预检 (Wait Pre-Audit)
    WaitPreAudit = 130,
}

impl PunishStatus {
    pub fn to_label(&self) -> &'static str {
        match self {
            Self::WaitPreAudit => "待预检",
            Self::WaitFiling => "待立案审批",
            Self::ApprovalInProgress => "呈批中",
            Self::Investigation => "调查中",
            Self::ForcefulExecution => "强制执行中",
            Self::Suspended => "中止调查",
            Self::Terminated => "终止调查",
            Self::LegalReview => "法制审核中",
            Self::WaitNotification => "待告知",
            Self::Hearing => "听证/申辩中",
            Self::Decision => "处罚决定",
            Self::Execution => "处罚执行",
            Self::Closed => "已结案",
            Self::WaitClose => "待结案归档",
        }
    }

    pub fn to_class(&self) -> &'static str {
        match self {
            Self::WaitPreAudit | Self::WaitFiling | Self::ApprovalInProgress => "status-init",
            Self::Investigation | Self::LegalReview | Self::WaitNotification | Self::Hearing => "status-process",
            Self::Decision | Self::Execution | Self::WaitClose => "status-active",
            Self::Suspended | Self::Terminated => "status-error",
            Self::Closed => "status-success",
            _ => "status-init",
        }
    }
}

/// 文书模板 ID 枚举
///
/// 消除惩罚流程中散布在 punish_*.rs 中的魔法数字，提升可维护性
///
/// 映射关系（根据业务状态机推演）：
/// - 1: 立案审批
/// - 2: 调查取证
/// - 3: 事先告知
/// - 4: 法制审核
/// - 5: 处罚执行
/// - 6: 处罚决定
/// - 7: 结案归档（可能不存在）
/// - 8: 听证程序
/// - 9: 补充调查
/// - 10: 复议
/// - 11: 复核
/// - 12: 行政复议
/// - 13: 诉讼
/// - 14: 案件移交
/// - 15: 案件移送
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateId {
    /// 立案审批
    Filing = 1,
    /// 调查取证
    Investigation = 2,
    /// 事先告知
    Notice = 3,
    /// 法制审核
    LegalReview = 4,
    /// 处罚执行
    Execution = 5,
    /// 处罚决定
    Decision = 6,
    /// 结案归档
    Completion = 7,
    /// 听证程序
    Hearing = 8,
    /// 补充调查
    SupplementaryInvestigation = 9,
    /// 支持复核
    Recheck = 10,
    /// 行政复议
    AdministrativeAppeal = 12,
    /// 诉讼
    Litigation = 13,
    /// 案件移交
    CaseTransfer = 14,
    /// 案件移送（刑法层级）
    CriminalTransfer = 15,
}

impl TemplateId {
    pub fn as_i32(self) -> i32 {
        self as i32
    }

    /// 根据业务状态码获取对应的模板 ID
    ///
    /// 映射表（TaskStatusEnum → TemplateId）：
    /// - 1000 FILINGCASE → Filing
    /// - 1100 INQUIRING → Investigation
    /// - 1200 WAIT_FB → Notice
    /// - 1300 PREINSPECTING → Filing (立项)
    /// - 1401 RESULT_REGISTERED → LegalReview
    /// - 1402 LEGAL_REVIEWING → Decision
    /// - 1403 RECITING_FEEDBACK → MedicalAppeal
    /// - 1500 PUNISH_HANDLING → Execution
    /// - 1601 HEARING → Hearing
    /// - 1700 END → Completion
    pub fn from_punish_status(status: i32) -> TemplateId {
        match status {
            1000 => Self::Filing,
            1100 => Self::Investigation,
            1200 => Self::Notice,
            1300 => Self::Filing, // 立案预检回归同一个模板
            1401 => Self::LegalReview,
            1402 => Self::Decision,
            1403 => Self::AdministrativeAppeal,
            1500 => Self::Execution,
            1601 => Self::Hearing,
            1700 => Self::Completion,
            1801 => Self::Litigation,
            1802 => Self::Execution,
            1901 => Self::Completion,
            _ => Self::Filing, // 默认退回到立案模板
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_punish_status_discriminants_match_documented_codes() {
        // 状态码是与后端契约，回归守卫防止误改
        assert_eq!(PunishStatus::WaitFiling as i32, 1000);
        assert_eq!(PunishStatus::Investigation as i32, 1100);
        assert_eq!(PunishStatus::LegalReview as i32, 1200);
        assert_eq!(PunishStatus::WaitNotification as i32, 1300);
        assert_eq!(PunishStatus::Hearing as i32, 1305);
        assert_eq!(PunishStatus::Decision as i32, 1400);
        assert_eq!(PunishStatus::Execution as i32, 1500);
        assert_eq!(PunishStatus::Closed as i32, 1600);
        assert_eq!(PunishStatus::WaitClose as i32, 1700);
        assert_eq!(PunishStatus::WaitPreAudit as i32, 130);
    }

    #[test]
    fn test_punish_status_labels_nonempty_and_distinct() {
        let all = [
            PunishStatus::WaitPreAudit,
            PunishStatus::WaitFiling,
            PunishStatus::ApprovalInProgress,
            PunishStatus::Investigation,
            PunishStatus::ForcefulExecution,
            PunishStatus::Suspended,
            PunishStatus::Terminated,
            PunishStatus::LegalReview,
            PunishStatus::WaitNotification,
            PunishStatus::Hearing,
            PunishStatus::Decision,
            PunishStatus::Execution,
            PunishStatus::Closed,
            PunishStatus::WaitClose,
        ];
        let mut labels: Vec<&str> = all.iter().map(|s| s.to_label()).collect();
        for label in &labels {
            assert!(!label.is_empty(), "状态标签不得为空");
        }
        labels.sort_unstable();
        let before = labels.len();
        labels.dedup();
        assert_eq!(before, labels.len(), "状态标签不得重复: {:?}", labels);
    }

    #[test]
    fn test_punish_status_classes_valid() {
        let valid_classes = ["status-init", "status-process", "status-active", "status-error", "status-success"];
        let all = [
            PunishStatus::WaitPreAudit,
            PunishStatus::WaitFiling,
            PunishStatus::ApprovalInProgress,
            PunishStatus::Investigation,
            PunishStatus::ForcefulExecution,
            PunishStatus::Suspended,
            PunishStatus::Terminated,
            PunishStatus::LegalReview,
            PunishStatus::WaitNotification,
            PunishStatus::Hearing,
            PunishStatus::Decision,
            PunishStatus::Execution,
            PunishStatus::Closed,
            PunishStatus::WaitClose,
        ];
        for s in all {
            let class = s.to_class();
            assert!(
                valid_classes.contains(&class),
                "未知样式类: {} -> {}",
                s.to_label(),
                class
            );
        }
    }

    #[test]
    fn test_template_id_discriminants() {
        assert_eq!(TemplateId::Filing.as_i32(), 1);
        assert_eq!(TemplateId::Investigation.as_i32(), 2);
        assert_eq!(TemplateId::Notice.as_i32(), 3);
        assert_eq!(TemplateId::LegalReview.as_i32(), 4);
        assert_eq!(TemplateId::Execution.as_i32(), 5);
        assert_eq!(TemplateId::Decision.as_i32(), 6);
        assert_eq!(TemplateId::Completion.as_i32(), 7);
        assert_eq!(TemplateId::Hearing.as_i32(), 8);
        assert_eq!(TemplateId::CriminalTransfer.as_i32(), 15);
    }

    #[test]
    fn test_from_punish_status_documented_mapping() {
        // 固化当前映射（与后端 TaskStatusEnum 对齐）
        assert!(matches!(TemplateId::from_punish_status(1000), TemplateId::Filing));
        assert!(matches!(TemplateId::from_punish_status(1100), TemplateId::Investigation));
        assert!(matches!(TemplateId::from_punish_status(1500), TemplateId::Execution));
        assert!(matches!(TemplateId::from_punish_status(1601), TemplateId::Hearing));
        assert!(matches!(TemplateId::from_punish_status(1700), TemplateId::Completion));

        // [语义冲突疑点 - 待后端确认]
        // PunishStatus::LegalReview = 1200（法制审核中），
        // 但 from_punish_status(1200) 返回 Notice（事先告知模板）。
        // 两个枚举对 1200 的业务语义不一致，当前测试仅固化现状，防止无意识漂移。
        assert!(matches!(TemplateId::from_punish_status(1200), TemplateId::Notice));
        assert!(matches!(TemplateId::from_punish_status(PunishStatus::LegalReview as i32), TemplateId::Notice));
    }

    #[test]
    fn test_from_punish_status_unknown_falls_back_to_filing() {
        assert!(matches!(TemplateId::from_punish_status(9999), TemplateId::Filing));
        assert!(matches!(TemplateId::from_punish_status(-1), TemplateId::Filing));
        assert!(matches!(TemplateId::from_punish_status(0), TemplateId::Filing));
    }

    #[test]
    fn test_all_punish_status_codes_map_to_some_template() {
        // 全状态码穷举：任何合法状态码都必须产出模板（不允许 panic）
        let all_codes = [
            130i32, 1000, 1001, 1100, 1105, 1110, 1120, 1200, 1300, 1305, 1400, 1500, 1600, 1700,
        ];
        for code in all_codes {
            let _ = TemplateId::from_punish_status(code);
        }
    }
}
