pub mod accessibility;
pub mod appearance;
pub mod applications;
pub mod extra;
pub mod language;
pub mod power;
pub mod service;
pub mod shortcuts;
pub mod storage;
pub mod system;
pub mod taskbar;
pub mod widgets;

use leptos::prelude::AnyView;

use crate::app::{AppState, SectionId};

pub fn render(state: AppState, section: SectionId) -> AnyView {
    match section {
        SectionId::Appearance => appearance::render(state),
        SectionId::Desktop => system::desktop(state),
        SectionId::Taskbar => taskbar::render(state),
        SectionId::Widgets => widgets::render(state),
        SectionId::Display => system::display(state),
        SectionId::Sound => system::sound(state),
        SectionId::Accessibility => accessibility::render(state),
        SectionId::Language => language::render(state),
        SectionId::Applications => applications::render(state),
        SectionId::Notifications => system::notifications(state),
        SectionId::DateTime => system::date_time(state),
        SectionId::Privacy => system::privacy(state),
        SectionId::Shortcuts => shortcuts::render(state),
        SectionId::Storage => storage::storage(state),
        SectionId::Power => power::render(state),
        SectionId::Updates => extra::updates(state),
        SectionId::Advanced => extra::advanced(state),
        SectionId::About => service::about(state),
        SectionId::Backup => service::backup(state),
    }
}
