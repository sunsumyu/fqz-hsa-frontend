use leptos::*;
use crate::pages::punishment_stage::{PunishmentStageView, PunishmentStageKind};

#[component]
pub fn PunishHearingPage() -> impl IntoView {
    view! { <PunishmentStageView stage=PunishmentStageKind::Hearing /> }
}
