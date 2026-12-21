//! Раздел «Клавиши и мышь»: редактор горячих клавиш и жестов.

use leptos::prelude::*;

use crate::app::AppState;
use crate::fields::{flag, text_field};
use crate::ui::{card_heading, note, page_header};

pub fn render(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    view! {
        {page_header(
            tr("Клавиши и мышь"),
            tr("Горячие клавиши оболочки: нажмите «Изменить» и введите своё сочетание, например Ctrl+K, Super+Space или PrintScreen."),
        )}
        <div class="card">
            {card_heading(tr("Основное"))}
            {flag(state, tr("Горячие клавиши"), tr("Включить все сочетания ниже."), |s| s.shortcuts.enabled, |s, v| s.shortcuts.enabled = v)}
            {flag(state, tr("Повтор клавиш"), tr("Удерживайте клавишу для повторного действия."), |s| s.shortcuts.repeat_keys, |s, v| s.shortcuts.repeat_keys = v)}
            {flag(state, tr("Колесо мыши на рабочем столе"), tr("Прокрутка на пустом столе переключает рабочие столы."), |s| s.shortcuts.wheel_switch, |s, v| s.shortcuts.wheel_switch = v)}
            {text_field(state, tr("Помощник Rustic AI"), tr("Открыть ассистента."), |s| s.shortcuts.ai_assistant.clone(), "Super+Space", |s, v| s.shortcuts.ai_assistant = v)}
            {text_field(state, tr("Поиск"), tr("Открыть поиск по приложениям и документам."), |s| s.shortcuts.search.clone(), "Ctrl+K", |s, v| s.shortcuts.search = v)}
            {text_field(state, tr("Настройки"), tr("Открыть окно настроек."), |s| s.shortcuts.settings.clone(), "Super+I", |s, v| s.shortcuts.settings = v)}
            {text_field(state, tr("Файлы"), tr("Открыть проводник."), |s| s.shortcuts.files.clone(), "Super+E", |s, v| s.shortcuts.files = v)}
            {text_field(state, tr("Терминал"), tr("Открыть терминал."), |s| s.shortcuts.terminal.clone(), "Ctrl+Alt+T", |s, v| s.shortcuts.terminal = v)}
            {text_field(state, tr("Приложения"), tr("Открыть меню всех приложений."), |s| s.shortcuts.apps_menu.clone(), "Super+A", |s, v| s.shortcuts.apps_menu = v)}
            {text_field(state, tr("Быстрые настройки"), tr("Открыть панель быстрых настроек."), |s| s.shortcuts.quick_settings.clone(), "Super+S", |s, v| s.shortcuts.quick_settings = v)}
            {text_field(state, tr("Календарь"), tr("Открыть календарь."), |s| s.shortcuts.calendar.clone(), "Super+C", |s, v| s.shortcuts.calendar = v)}
            {text_field(state, tr("Уведомления"), tr("Открыть центр уведомлений."), |s| s.shortcuts.notifications.clone(), "Super+N", |s, v| s.shortcuts.notifications = v)}
        </div>
        <div class="card">
            {card_heading(tr("Рабочие столы и окна"))}
            {text_field(state, tr("Следующий рабочий стол"), tr("Переключиться вперёд."), |s| s.shortcuts.next_workspace.clone(), "Ctrl+Alt+Right", |s, v| s.shortcuts.next_workspace = v)}
            {text_field(state, tr("Предыдущий рабочий стол"), tr("Переключиться назад."), |s| s.shortcuts.prev_workspace.clone(), "Ctrl+Alt+Left", |s, v| s.shortcuts.prev_workspace = v)}
            {text_field(state, tr("Развернуть окно"), tr("Активное окно на весь экран."), |s| s.shortcuts.maximize.clone(), "Super+Up", |s, v| s.shortcuts.maximize = v)}
            {text_field(state, tr("Свернуть окно"), tr("Свернуть активное окно."), |s| s.shortcuts.minimize.clone(), "Super+Down", |s, v| s.shortcuts.minimize = v)}
            {text_field(state, tr("Прикрепить влево"), tr("Прижать активное окно к левому краю."), |s| s.shortcuts.tile_left.clone(), "Super+Left", |s, v| s.shortcuts.tile_left = v)}
            {text_field(state, tr("Прикрепить вправо"), tr("Прижать активное окно к правому краю."), |s| s.shortcuts.tile_right.clone(), "Super+Right", |s, v| s.shortcuts.tile_right = v)}
            {text_field(state, tr("Показать рабочий стол"), tr("Свернуть все окна."), |s| s.shortcuts.show_desktop.clone(), "Super+D", |s, v| s.shortcuts.show_desktop = v)}
        </div>
        <div class="card">
            {card_heading(tr("Приватность и снимки"))}
            {text_field(state, tr("Приватный режим"), tr("Скрыть окна и уведомления."), |s| s.shortcuts.private_hotkey.clone(), "Super+L", |s, v| s.shortcuts.private_hotkey = v)}
            {text_field(state, tr("Буфер обмена"), tr("Открыть менеджер буфера обмена."), |s| s.shortcuts.clipboard.clone(), "Super+V", |s, v| s.shortcuts.clipboard = v)}
            {text_field(state, tr("Скриншот"), tr("Сделать снимок экрана."), |s| s.shortcuts.screenshot.clone(), "PrintScreen", |s, v| s.shortcuts.screenshot = v)}
        </div>
        {note("layout-grid", Some(tr("Формат сочетаний.")), tr("Модификаторы: Ctrl, Alt, Shift, Super. Клавиши: буквы, цифры, Space, Enter, Tab, Escape, Left/Right/Up/Down, PrintScreen, F1–F12."))}
    }
    .into_any()
}
