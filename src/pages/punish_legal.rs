use leptos::*;
use crate::pages::punishment_stage::{PunishmentStageView, PunishmentStageKind};

#[component]
pub fn PunishLegalPage() -> impl IntoView {
    view! { <PunishmentStageView stage=PunishmentStageKind::LegalReview /> }
}
