//! Раздел «Специальные возможности».

use leptos::prelude::*;

use crate::app::AppState;
use crate::fields::{flag, range};
use crate::ui::{card_heading, note, page_header};

pub fn render(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    view! {
        {page_header(
            tr("Специальные возможности"),
            tr("Контраст, читаемость, движение и клавиатура для комфортной работы."),
        )}
        <div class="card">
            {card_heading(tr("Зрение и читаемость"))}
            {flag(state, tr("Высокий контраст"), tr("Усиливает контраст текста, рамок и элементов управления."), |s| s.accessibility.high_contrast, |s, v| s.accessibility.high_contrast = v)}
            {range(state, tr("Масштаб текста"), tr("Увеличивает размер текста интерфейса, 90–150 %."), |s| s.accessibility.text_scale, 90, 150, 5, "%", |s, v| s.accessibility.text_scale = v)}
            {range(state, tr("Размер курсора"), tr("Крупнее курсор мыши, 16–40 px."), |s| s.accessibility.cursor_size, 16, 40, 2, " px", |s, v| s.accessibility.cursor_size = v)}
            {flag(state, tr("Подчёркивать ссылки"), tr("Все ссылки в интерфейсе подчёркиваются."), |s| s.accessibility.underline_links, |s, v| s.accessibility.underline_links = v)}
            {flag(state, tr("Уменьшить прозрачность"), tr("Убрать размытие и полупрозрачность панелей."), |s| s.accessibility.reduce_transparency, |s, v| s.accessibility.reduce_transparency = v)}
            {flag(state, tr("Меньше анимации"), tr("Отключить плавные переходы и движение."), |s| s.accessibility.reduce_animations, |s, v| s.accessibility.reduce_animations = v)}
            {flag(state, tr("Всегда видимые скроллбары"), tr("Не скрывать полосы прокрутки."), |s| s.accessibility.scrollbar_always, |s, v| s.accessibility.scrollbar_always = v)}
        </div>
        <div class="card">
            {card_heading(tr("Фокус и управление"))}
            {flag(state, tr("Всегда показывать фокус"), tr("Рамка фокуса остаётся видимой на активном элементе."), |s| s.accessibility.always_focus, |s, v| s.accessibility.always_focus = v)}
            {range(state, tr("Толщина рамки фокуса"), tr("1–4 px."), |s| s.accessibility.focus_ring, 1, 4, 1, " px", |s, v| s.accessibility.focus_ring = v)}
            {flag(state, tr("Увеличенные цели"), tr("Больше кнопки и области нажатия."), |s| s.accessibility.larger_targets, |s, v| s.accessibility.larger_targets = v)}
            {flag(state, tr("Залипание клавиш"), tr("Модификаторы Ctrl/Alt/Shift срабатывают по очереди."), |s| s.accessibility.sticky_keys, |s, v| s.accessibility.sticky_keys = v)}
            {flag(state, tr("Фильтр ввода"), tr("Игнорировать короткие случайные нажатия клавиш."), |s| s.accessibility.filter_keys, |s, v| s.accessibility.filter_keys = v)}
            {flag(state, tr("Экранная клавиатура"), tr("Показывать экранную клавиатуру для ввода."), |s| s.accessibility.on_screen_keyboard, |s, v| s.accessibility.on_screen_keyboard = v)}
            {flag(state, tr("Подсказки скринридера"), tr("Расширенные голосовые описания элементов."), |s| s.accessibility.screen_reader, |s, v| s.accessibility.screen_reader = v)}
            {flag(state, tr("Подавление вспышек"), tr("Уменьшать яркие мигающие эффекты."), |s| s.accessibility.flash_reduction, |s, v| s.accessibility.flash_reduction = v)}
        </div>
        {note("activity", Some(tr("Применяется сразу.")), tr("Часть настроек меняет оболочку мгновенно; остальные сохраняются в профиль и доступны приложениям."))}
    }
    .into_any()
}
