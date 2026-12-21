//! Разделы «Файлы и хранилище», «Специальные возможности», «Клавиши и мышь»
//! и другие расширенные разделы настроек.

use leptos::prelude::*;
use ruston_settings_core::settings::{FileListView, FileSort};

use crate::app::AppState;
use crate::fields::{choice, flag, text_field};
use crate::ui::{card_heading, page_header};

fn view_name(v: FileListView) -> String {
    match v {
        FileListView::Grid => "grid",
        FileListView::List => "list",
    }
    .to_owned()
}

fn sort_name(v: FileSort) -> String {
    match v {
        FileSort::Name => "name",
        FileSort::Date => "date",
        FileSort::Size => "size",
        FileSort::Type => "type",
    }
    .to_owned()
}

pub fn storage(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    view! {
        {page_header(
            tr("Файлы и хранилище"),
            tr("Проводник, сортировка, корзина и недавние документы."),
        )}
        <div class="card">
            {card_heading(tr("Файлы"))}
            {flag(state, tr("Скрытые файлы"), tr("Показывать файлы и папки, начинающиеся с точки."), |s| s.storage.show_hidden, |s, v| s.storage.show_hidden = v)}
            {flag(state, tr("Расширения файлов"), tr("Показывать расширение в имени файла."), |s| s.storage.show_extensions, |s, v| s.storage.show_extensions = v)}
            {choice(
                state,
                tr("Вид списка"),
                tr("Сетка значков или подробный список."),
                |s| view_name(s.storage.file_view),
                vec![("grid".to_owned(), tr("Сетка")), ("list".to_owned(), tr("Список"))],
                |s, v| s.storage.file_view = if v == "list" { FileListView::List } else { FileListView::Grid },
            )}
            {choice(
                state,
                tr("Сортировка"),
                tr("По имени, дате, размеру или типу."),
                |s| sort_name(s.storage.sort_by),
                vec![
                    ("name".to_owned(), tr("Имя")),
                    ("date".to_owned(), tr("Дата")),
                    ("size".to_owned(), tr("Размер")),
                    ("type".to_owned(), tr("Тип")),
                ],
                |s, v| {
                    s.storage.sort_by = match v.as_str() {
                        "date" => FileSort::Date,
                        "size" => FileSort::Size,
                        "type" => FileSort::Type,
                        _ => FileSort::Name,
                    };
                },
            )}
            {flag(state, tr("Папки сверху"), tr("Сначала показывать папки, затем файлы."), |s| s.storage.folders_first, |s, v| s.storage.folders_first = v)}
            {flag(state, tr("Быстрый доступ"), tr("Показывать закреплённые папки в боковой панели проводника."), |s| s.storage.quick_access, |s, v| s.storage.quick_access = v)}
            {text_field(state, tr("Папка загрузок"), tr("Отображаемое имя папки загрузок."), |s| s.storage.downloads_name.clone(), "Загрузки", |s, v| s.storage.downloads_name = v)}
            {text_field(state, tr("Папка документов"), tr("Отображаемое имя папки документов."), |s| s.storage.documents_name.clone(), "Документы", |s, v| s.storage.documents_name = v)}
        </div>
        <div class="card">
            {card_heading(tr("Корзина и недавнее"))}
            {flag(state, tr("Корзина"), tr("Удалённые файлы сначала попадают в корзину."), |s| s.storage.trash_enabled, |s, v| s.storage.trash_enabled = v)}
            {choice(
                state,
                tr("Автоочистка корзины"),
                tr("Через сколько дней автоматически очищать корзину."),
                |s| s.storage.trash_auto_empty_days.to_string(),
                vec![
                    ("0".to_owned(), tr("Никогда")),
                    ("7".to_owned(), tr("7 дней")),
                    ("14".to_owned(), tr("14 дней")),
                    ("30".to_owned(), tr("30 дней")),
                    ("90".to_owned(), tr("90 дней")),
                ],
                |s, v| s.storage.trash_auto_empty_days = v.parse().unwrap_or(0),
            )}
            {choice(
                state,
                tr("Лимит корзины"),
                tr("Максимальный размер корзины."),
                |s| s.storage.trash_max_mb.to_string(),
                vec![
                    ("250".to_owned(), "250 МБ".to_owned()),
                    ("500".to_owned(), "500 МБ".to_owned()),
                    ("1000".to_owned(), "1 ГБ".to_owned()),
                    ("5000".to_owned(), "5 ГБ".to_owned()),
                ],
                |s, v| s.storage.trash_max_mb = v.parse().unwrap_or(1000),
            )}
            {flag(state, tr("Подтверждать удаление"), tr("Спрашивать перед отправкой файлов в корзину."), |s| s.storage.trash_confirm, |s, v| s.storage.trash_confirm = v)}
            {choice(
                state,
                tr("Недавние документы"),
                tr("Сколько последних документов помнить."),
                |s| s.storage.recent_documents_limit.to_string(),
                vec![
                    ("5".to_owned(), "5".to_owned()),
                    ("10".to_owned(), "10".to_owned()),
                    ("20".to_owned(), "20".to_owned()),
                    ("50".to_owned(), "50".to_owned()),
                ],
                |s, v| s.storage.recent_documents_limit = v.parse().unwrap_or(10),
            )}
            {flag(state, tr("Недавние в поиске"), tr("Учитывать недавние документы в поиске оболочки."), |s| s.storage.recent_in_search, |s, v| s.storage.recent_in_search = v)}
        </div>
    }
    .into_any()
}
