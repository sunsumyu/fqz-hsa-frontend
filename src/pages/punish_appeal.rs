use leptos::*;
use crate::pages::punishment_stage::{PunishmentStageView, PunishmentStageKind};

#[component]
pub fn PunishAppealPage() -> impl IntoView {
    view! { <PunishmentStageView stage=PunishmentStageKind::Appeal /> }
}
