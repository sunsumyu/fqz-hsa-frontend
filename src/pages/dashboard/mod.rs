//! Deep Module: Dashboard
//!
//! Subcomponents:
//! - `sorter`: Encapsulated Strategy and sorting state for model metrics table.
//! - `kpi`: Top-level overview cards (tokens, cost, RPD, models).
//! - `table`: Searchable, filterable, sortable model consumption data table.
//! - `trace`: OpenTelemetry reasoning execution trajectory graph.
//! - `page`: Page coordinator.
//!
//! Public Interface:
//! - `DashboardPage`: Route component.
//! - `ModelTableSorter`, `SortColumn`: Sorting value objects and strategies.

pub mod sorter;
pub mod kpi;
pub mod table;
pub mod trace;
pub mod page;

pub use page::DashboardPage;
pub use sorter::{ModelTableSorter, SortColumn};
