use leptos::*;
use crate::pages::punishment_stage::{PunishmentStageView, PunishmentStageKind};

#[component]
pub fn PunishInvestigationPage() -> impl IntoView {
    view! { <PunishmentStageView stage=PunishmentStageKind::Investigation /> }
}
