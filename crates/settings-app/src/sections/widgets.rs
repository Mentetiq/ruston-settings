//! Раздел «Виджеты»: системный монитор, заметки и календарь на рабочем столе.

use leptos::prelude::*;
use ruston_settings_core::settings::WidgetSize;

use crate::app::AppState;
use crate::fields::{choice, flag, range, text_field};
use crate::ui::{card_heading, note, page_header};

fn size_name(v: WidgetSize) -> String {
    match v {
        WidgetSize::Small => "small",
        WidgetSize::Medium => "medium",
        WidgetSize::Large => "large",
    }
    .to_owned()
}

fn size_options(tr: &dyn Fn(&str) -> String) -> Vec<(String, String)> {
    vec![
        ("small".to_owned(), tr("Маленький")),
        ("medium".to_owned(), tr("Средний")),
        ("large".to_owned(), tr("Большой")),
    ]
}

fn size_of(v: &str) -> WidgetSize {
    match v {
        "small" => WidgetSize::Small,
        "large" => WidgetSize::Large,
        _ => WidgetSize::Medium,
    }
}

pub fn render(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    view! {
        {page_header(
            tr("Виджеты"),
            tr("Виджеты рабочего стола: системный монитор, заметки и календарь. Позиция задаётся в процентах экрана."),
        )}
        <div class="card">
            {card_heading(tr("Общие"))}
            {flag(state, tr("Виджеты включены"), tr("Показывать виджеты на рабочем столе."), |s| s.widgets.enabled, |s, v| s.widgets.enabled = v)}
            {flag(state, tr("Привязка к сетке"), tr("Притягивать виджеты к шагу сетки."), |s| s.widgets.snap_to_grid, |s, v| s.widgets.snap_to_grid = v)}
            {range(state, tr("Шаг сетки"), tr("8–64 px."), |s| s.widgets.grid_size, 8, 64, 4, " px", |s, v| s.widgets.grid_size = v)}
            {range(state, tr("Прозрачность виджетов"), tr("30–100 %."), |s| s.widgets.opacity, 30, 100, 5, "%", |s, v| s.widgets.opacity = v)}
        </div>
        <div class="card">
            {card_heading(tr("Системный монитор"))}
            {flag(state, tr("Показывать"), tr("Виджет с ядрами, памятью, диском и сетью."), |s| s.widgets.monitor_enabled, |s, v| s.widgets.monitor_enabled = v)}
            {choice(state, tr("Размер"), tr("Размер виджета."), |s| size_name(s.widgets.monitor_size), size_options(&tr), |s, v| s.widgets.monitor_size = size_of(&v))}
            {range(state, tr("Позиция по горизонтали"), tr("0–100 % ширины экрана."), |s| s.widgets.monitor_x, 0, 100, 1, "%", |s, v| s.widgets.monitor_x = v)}
            {range(state, tr("Позиция по вертикали"), tr("0–100 % высоты экрана."), |s| s.widgets.monitor_y, 0, 100, 1, "%", |s, v| s.widgets.monitor_y = v)}
            {flag(state, tr("Ядра CPU"), tr("Показывать количество ядер."), |s| s.widgets.monitor_cpu, |s, v| s.widgets.monitor_cpu = v)}
            {flag(state, tr("Память"), tr("Показывать использование памяти."), |s| s.widgets.monitor_memory, |s, v| s.widgets.monitor_memory = v)}
            {flag(state, tr("Диск"), tr("Показывать накопитель."), |s| s.widgets.monitor_disk, |s, v| s.widgets.monitor_disk = v)}
            {flag(state, tr("Сеть"), tr("Показывать состояние сети."), |s| s.widgets.monitor_network, |s, v| s.widgets.monitor_network = v)}
            {choice(
                state,
                tr("Обновление"),
                tr("Как часто обновлять показатели."),
                |s| s.widgets.monitor_refresh.to_string(),
                vec![("1".to_owned(), "1 с".to_owned()), ("2".to_owned(), "2 с".to_owned()), ("5".to_owned(), "5 с".to_owned())],
                |s, v| s.widgets.monitor_refresh = v.parse().unwrap_or(2),
            )}
        </div>
        <div class="card">
            {card_heading(tr("Заметка"))}
            {flag(state, tr("Показывать"), tr("Стикер с текстом на рабочем столе."), |s| s.widgets.notes_enabled, |s, v| s.widgets.notes_enabled = v)}
            {text_field(state, tr("Текст заметки"), tr("Текст виджета-заметки."), |s| s.widgets.notes_text.clone(), "Заметка", |s, v| s.widgets.notes_text = v)}
            {choice(state, tr("Размер"), tr("Размер виджета."), |s| size_name(s.widgets.notes_size), size_options(&tr), |s, v| s.widgets.notes_size = size_of(&v))}
            {range(state, tr("Позиция по горизонтали"), tr("0–100 % ширины экрана."), |s| s.widgets.notes_x, 0, 100, 1, "%", |s, v| s.widgets.notes_x = v)}
            {range(state, tr("Позиция по вертикали"), tr("0–100 % высоты экрана."), |s| s.widgets.notes_y, 0, 100, 1, "%", |s, v| s.widgets.notes_y = v)}
        </div>
        <div class="card">
            {card_heading(tr("Календарь"))}
            {flag(state, tr("Показывать"), tr("Мини-календарь текущего месяца."), |s| s.widgets.calendar_enabled, |s, v| s.widgets.calendar_enabled = v)}
            {choice(state, tr("Размер"), tr("Размер виджета."), |s| size_name(s.widgets.calendar_size), size_options(&tr), |s, v| s.widgets.calendar_size = size_of(&v))}
            {range(state, tr("Позиция по горизонтали"), tr("0–100 % ширины экрана."), |s| s.widgets.calendar_x, 0, 100, 1, "%", |s, v| s.widgets.calendar_x = v)}
            {range(state, tr("Позиция по вертикали"), tr("0–100 % высоты экрана."), |s| s.widgets.calendar_y, 0, 100, 1, "%", |s, v| s.widgets.calendar_y = v)}
        </div>
        {note("layout-grid", Some(tr("Применяется сразу.")), tr("Виджеты показываются под окнами и не мешают доке и панели задач. Позицию можно менять ползунками в процентах."))}
    }
    .into_any()
}
