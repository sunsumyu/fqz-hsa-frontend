use leptos::*;
use crate::pages::punishment_stage::{PunishmentStageView, PunishmentStageKind};

#[component]
pub fn ConfirmFinishPage() -> impl IntoView {
    view! { <PunishmentStageView stage=PunishmentStageKind::ConfirmFinish /> }
}
