pub mod appearance;
pub mod applications;
pub mod language;
pub mod service;
pub mod system;
pub mod taskbar;

use leptos::prelude::AnyView;

use crate::app::{AppState, SectionId};

pub fn render(state: AppState, section: SectionId) -> AnyView {
    match section {
        SectionId::Appearance => appearance::render(state),
        SectionId::Desktop => system::desktop(state),
        SectionId::Taskbar => taskbar::render(state),
        SectionId::Display => system::display(state),
        SectionId::Sound => system::sound(state),
        SectionId::Language => language::render(state),
        SectionId::Applications => applications::render(state),
        SectionId::Notifications => system::notifications(state),
        SectionId::DateTime => system::date_time(state),
        SectionId::Privacy => system::privacy(state),
        SectionId::About => service::about(state),
        SectionId::Backup => service::backup(state),
    }
}
