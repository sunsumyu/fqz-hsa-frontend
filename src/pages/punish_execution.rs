use leptos::*;
use crate::pages::punishment_stage::{PunishmentStageView, PunishmentStageKind};

#[component]
pub fn PunishExecutionPage() -> impl IntoView {
    view! { <PunishmentStageView stage=PunishmentStageKind::Execution /> }
}
