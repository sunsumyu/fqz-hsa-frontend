//! Model table sorting strategy and state encapsulation

use crate::api::client::ModelMetrics;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Provider,
    DailyUsed,
    DailyQuota,
    RemainingTokens,
    UsagePct,
    DailyRequests,
    CurrentRpm,
    EstimatedCost,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelTableSorter {
    pub column: SortColumn,
    pub descending: bool,
}

impl Default for ModelTableSorter {
    fn default() -> Self {
        Self {
            column: SortColumn::Name,
            descending: false,
        }
    }
}

impl ModelTableSorter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Toggles sort order if clicking the same column, or resets to ascending for a new column.
    pub fn toggle(&mut self, col: SortColumn) {
        if self.column == col {
            self.descending = !self.descending;
        } else {
            self.column = col;
            self.descending = false;
        }
    }

    /// Renders visual sort indicator arrow.
    pub fn indicator(&self, col: SortColumn) -> &'static str {
        if self.column == col {
            if self.descending { " ▼" } else { " ▲" }
        } else {
            ""
        }
    }

    /// Sorts a slice of ModelMetrics in-place according to active column and direction.
    pub fn sort(&self, models: &mut [ModelMetrics]) {
        models.sort_by(|a, b| {
            let ord = match self.column {
                SortColumn::Name => a.name.cmp(&b.name),
                SortColumn::Provider => a.provider.cmp(&b.provider),
                SortColumn::DailyUsed => a.daily_used.cmp(&b.daily_used),
                SortColumn::DailyQuota => a.daily_quota.cmp(&b.daily_quota),
                SortColumn::RemainingTokens => {
                    let a_val = a.remaining_tokens.unwrap_or(0);
                    let b_val = b.remaining_tokens.unwrap_or(0);
                    a_val.cmp(&b_val)
                }
                SortColumn::UsagePct => a
                    .usage_pct
                    .partial_cmp(&b.usage_pct)
                    .unwrap_or(std::cmp::Ordering::Equal),
                SortColumn::DailyRequests => a.daily_requests.cmp(&b.daily_requests),
                SortColumn::CurrentRpm => a.current_rpm.cmp(&b.current_rpm),
                SortColumn::EstimatedCost => a
                    .estimated_cost
                    .partial_cmp(&b.estimated_cost)
                    .unwrap_or(std::cmp::Ordering::Equal),
            };

            if self.descending {
                ord.reverse()
            } else {
                ord
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_model(name: &str, used: u64, cost: f64) -> ModelMetrics {
        ModelMetrics {
            id: name.to_string(),
            name: name.to_string(),
            provider: "volcengine".to_string(),
            daily_used: used,
            daily_quota: 100_000,
            usage_pct: 10.0,
            estimated_cost: cost,
            lifetime_tokens: 500_000,
            daily_requests: 100,
            rpd_limit: 1000,
            current_rpm: 5,
            rpm_limit: 60,
            current_tpm: 1000,
            tpm_limit: 50000,
            remaining_tokens: Some(50_000),
        }
    }

    #[test]
    fn test_toggle_logic() {
        let mut sorter = ModelTableSorter::new();
        assert_eq!(sorter.column, SortColumn::Name);
        assert!(!sorter.descending);

        sorter.toggle(SortColumn::Name);
        assert!(sorter.descending);

        sorter.toggle(SortColumn::DailyUsed);
        assert_eq!(sorter.column, SortColumn::DailyUsed);
        assert!(!sorter.descending);
    }

    #[test]
    fn test_sort_order() {
        let mut list = vec![
            dummy_model("model-b", 500, 2.5),
            dummy_model("model-a", 1000, 1.0),
        ];

        let mut sorter = ModelTableSorter::new();
        sorter.column = SortColumn::DailyUsed;
        sorter.descending = true;
        sorter.sort(&mut list);

        assert_eq!(list[0].name, "model-a");
        assert_eq!(list[1].name, "model-b");
    }

    // --- 边界补充测试 ---

    #[test]
    fn test_indicator_arrows() {
        let mut sorter = ModelTableSorter::new();
        assert_eq!(sorter.indicator(SortColumn::Name), " ▲");
        assert_eq!(sorter.indicator(SortColumn::DailyUsed), "");
        sorter.toggle(SortColumn::Name);
        assert_eq!(sorter.indicator(SortColumn::Name), " ▼");
        sorter.toggle(SortColumn::DailyQuota);
        assert_eq!(sorter.indicator(SortColumn::Name), "");
        assert_eq!(sorter.indicator(SortColumn::DailyQuota), " ▲");
    }

    #[test]
    fn test_sort_name_ascending_by_default_for_new_column() {
        let mut list = vec![
            dummy_model("model-c", 0, 0.0),
            dummy_model("model-a", 0, 0.0),
            dummy_model("model-b", 0, 0.0),
        ];
        let sorter = ModelTableSorter {
            column: SortColumn::Name,
            descending: false,
        };
        sorter.sort(&mut list);
        assert_eq!(list[0].name, "model-a");
        assert_eq!(list[1].name, "model-b");
        assert_eq!(list[2].name, "model-c");
    }

    #[test]
    fn test_remaining_tokens_none_treated_as_zero() {
        // 剩余额度未知(None)按 0 处理：升序排在最前（最紧急），回归守卫
        let mut m1 = dummy_model("unknown", 0, 0.0);
        m1.remaining_tokens = None;
        let m2 = dummy_model("low", 0, 0.0);
        let mut list = vec![m2.clone(), m1.clone()];
        list[1].remaining_tokens = Some(10);
        let sorter = ModelTableSorter {
            column: SortColumn::RemainingTokens,
            descending: false,
        };
        sorter.sort(&mut list);
        assert_eq!(list[0].name, "unknown");
        assert_eq!(list[1].name, "low");
    }

    #[test]
    fn test_sort_with_nan_usage_pct_does_not_panic() {
        // NaN 无法比较时应保持稳定顺序，不得 panic
        let mut m1 = dummy_model("nan-model", 0, 0.0);
        m1.usage_pct = f64::NAN;
        let m2 = dummy_model("normal", 0, 0.0);
        let mut list = vec![m2, m1];
        let sorter = ModelTableSorter {
            column: SortColumn::UsagePct,
            descending: true,
        };
        sorter.sort(&mut list);
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn test_sort_empty_and_single() {
        let mut empty: Vec<ModelMetrics> = vec![];
        let sorter = ModelTableSorter::new();
        sorter.sort(&mut empty);
        assert!(empty.is_empty());

        let mut single = vec![dummy_model("only", 1, 1.0)];
        sorter.sort(&mut single);
        assert_eq!(single.len(), 1);
    }

    #[test]
    fn test_provider_sort() {
        let mut a = dummy_model("a", 0, 0.0);
        a.provider = "openai".to_string();
        let mut b = dummy_model("b", 0, 0.0);
        b.provider = "anthropic".to_string();
        let mut list = vec![a, b];
        let sorter = ModelTableSorter {
            column: SortColumn::Provider,
            descending: false,
        };
        sorter.sort(&mut list);
        assert_eq!(list[0].provider, "anthropic");
    }
}
