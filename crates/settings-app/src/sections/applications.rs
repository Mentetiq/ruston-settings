//! Раздел «Приложения»: каталог из `catalog/apps.json`, отключение/включение,
//! удаление/установка, автозагрузка, фильтры и поиск.

use leptos::prelude::*;
use ruston_settings_core::catalog::{self, CatalogApp};
use ruston_settings_core::settings::Settings;

use crate::app::AppState;
use crate::bridge;
use crate::fields::{choice, flag, range, select_field};
use crate::icons::{Icon, catalog_icon};
use crate::ui::{card_heading, note, page_header, row, toggle};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Enabled,
    Disabled,
    Removed,
}

const FILTERS: [(&str, &str); 5] = [
    ("all", "Все"),
    ("enabled", "Включённые"),
    ("disabled", "Отключённые"),
    ("removed", "Удалённые"),
    ("autostart", "Автозагрузка"),
];

fn kind_of(s: &Settings, app: &CatalogApp) -> Kind {
    if app.can_remove && s.apps.removed.iter().any(|id| id == &app.id) {
        Kind::Removed
    } else if app.can_disable && s.apps.disabled.iter().any(|id| id == &app.id) {
        Kind::Disabled
    } else {
        Kind::Enabled
    }
}

fn set_enabled(state: AppState, app: &'static CatalogApp, on: bool) {
    if !app.can_disable {
        return;
    }
    state.upd(|s| {
        if on {
            s.apps.disabled.retain(|id| id != &app.id);
        } else if !s.apps.disabled.iter().any(|id| id == &app.id) {
            s.apps.disabled.push(app.id.clone());
        }
    });
    let key = if on {
        "«{name}» включено"
    } else {
        "«{name}» отключено"
    };
    state.notify(state.trv(key, &[("name", &app.name)]), false);
}

fn toggle_autostart(state: AppState, app: &'static CatalogApp, was_on: bool) {
    state.upd(|s| {
        if was_on {
            s.apps.autostart.retain(|id| id != &app.id);
        } else if !s.apps.autostart.iter().any(|id| id == &app.id) {
            s.apps.autostart.push(app.id.clone());
        }
    });
    let key = if was_on {
        "«{name}» больше не запускается при входе"
    } else {
        "«{name}» будет запускаться при входе"
    };
    state.notify(state.trv(key, &[("name", &app.name)]), false);
}

fn install_app(state: AppState, app: &'static CatalogApp) {
    state.upd(|s| {
        s.apps.removed.retain(|id| id != &app.id);
        s.apps.disabled.retain(|id| id != &app.id);
    });
    state.notify(
        state.trv("«{name}» установлено", &[("name", &app.name)]),
        false,
    );
}

fn confirm_remove(state: AppState, app: CatalogApp, with_data: bool) {
    state.upd(|s| {
        if !s.apps.removed.iter().any(|id| id == &app.id) {
            s.apps.removed.push(app.id.clone());
        }
        s.apps.disabled.retain(|id| id != &app.id);
    });
    let key = if with_data {
        "«{name}» удалено вместе с данными"
    } else {
        "«{name}» удалено — вернуть можно кнопкой «Установить»"
    };
    state.notify(state.trv(key, &[("name", &app.name)]), false);
}

fn restore_all(state: AppState) {
    let affected: std::collections::BTreeSet<String> = state.settings.with(|s| {
        s.apps
            .disabled
            .iter()
            .filter(|id| {
                catalog::apps()
                    .iter()
                    .any(|a| &a.id == *id && a.can_disable)
            })
            .chain(
                s.apps
                    .removed
                    .iter()
                    .filter(|id| catalog::apps().iter().any(|a| &a.id == *id && a.can_remove)),
            )
            .cloned()
            .collect()
    });
    if affected.is_empty() {
        state.notify(state.tr("Все стандартные приложения уже на месте"), false);
        return;
    }
    state.upd(|s| {
        s.apps.disabled.clear();
        s.apps.removed.clear();
    });
    let count = affected.len().to_string();
    state.notify(
        state.trv(
            "Стандартные приложения восстановлены: {n}",
            &[("n", &count)],
        ),
        false,
    );
}

pub fn render(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    let filter = RwSignal::new("all".to_owned());
    let query = RwSignal::new(String::new());
    let to_remove: RwSignal<Option<CatalogApp>> = RwSignal::new(None);
    let remove_data = RwSignal::new(false);

    let counts = move || -> [usize; 5] {
        let mut result = [0usize; 5];
        let apps = catalog::apps();
        result[0] = apps.len();
        let s = state.settings.get();
        for app in apps {
            match kind_of(&s, app) {
                Kind::Enabled => {
                    result[1] += 1;
                    if s.apps.autostart.iter().any(|id| id == &app.id) {
                        result[4] += 1;
                    }
                }
                Kind::Disabled => result[2] += 1,
                Kind::Removed => result[3] += 1,
            }
        }
        result
    };

    let chips = FILTERS
        .iter()
        .enumerate()
        .map(|(index, (value, label))| {
            let value = *value;
            view! {
                <button
                    type="button"
                    class=move || if filter.get() == value { "chip on" } else { "chip" }
                    on:click=move |_| filter.set(value.to_owned())
                >
                    {tr(label)}
                    <em>{move || counts()[index]}</em>
                </button>
            }
        })
        .collect_view();

    let list_view = move || {
        let s = state.settings.get();
        let active_filter = filter.get();
        let needle = query.get().trim().to_lowercase();
        let lang = state.lang.get();
        let word = |key: &str| ruston_settings_core::translate(lang, key);
        let items: Vec<&'static CatalogApp> = catalog::apps()
            .iter()
            .filter(|app| {
                let kind = kind_of(&s, app);
                let ok_filter = match active_filter.as_str() {
                    "all" => true,
                    "enabled" => kind == Kind::Enabled,
                    "disabled" => kind == Kind::Disabled,
                    "removed" => kind == Kind::Removed,
                    "autostart" => {
                        kind == Kind::Enabled && s.apps.autostart.iter().any(|id| id == &app.id)
                    }
                    _ => true,
                };
                let haystack = format!(
                    "{} {} {}",
                    app.name.to_lowercase(),
                    app.description.to_lowercase(),
                    word(catalog::category_key(&app.category)).to_lowercase()
                );
                ok_filter && (needle.is_empty() || haystack.contains(&needle))
            })
            .collect();

        if items.is_empty() {
            let empty_key = match active_filter.as_str() {
                "autostart" => {
                    "Пока ни одно приложение не запускается при входе. Включите «Авто» у нужного приложения."
                }
                "removed" => "Удалённых приложений нет.",
                "disabled" => "Отключённых приложений нет.",
                _ => "Ничего не найдено.",
            };
            return view! { <div class="emptyApps">{word(empty_key)}</div> }.into_any();
        }

        let rows = items
            .into_iter()
            .map(|app| {
                let kind = kind_of(&s, app);
                let removed = kind == Kind::Removed;
                let disabled = kind == Kind::Disabled;
                let auto = s.apps.autostart.iter().any(|id| id == &app.id);
                let show_auto = app.can_disable && !removed;
                let row_class = match kind {
                    Kind::Enabled => "appRow enabled",
                    Kind::Disabled => "appRow disabled",
                    Kind::Removed => "appRow removed",
                };
                let auto_class = if auto { "autoBtn on" } else { "autoBtn" };
                let auto_title = if disabled {
                    word("Автозапуск приостановлен, пока приложение отключено")
                } else if auto {
                    word("Не запускать при входе")
                } else {
                    word("Запускать при входе")
                };
                view! {
                    <div class=row_class>
                        <span
                            class=if app.logo.is_empty() {
                                "appIcon"
                            } else {
                                "appIcon logo"
                            }
                            style=if app.logo.is_empty() {
                                format!("background: linear-gradient(140deg, {});", app.gradient)
                            } else {
                                String::new()
                            }
                        >
                            {if app.logo.is_empty() {
                                view! { <Icon name=catalog_icon(&app.icon) size=20 /> }.into_any()
                            } else {
                                view! {
                                    <img
                                        class="appLogo"
                                        src=app.logo.clone()
                                        alt=""
                                        draggable="false"
                                    />
                                }
                                .into_any()
                            }}
                        </span>
                        <div class="appText">
                            <div class="appName">
                                {app.name.clone()}
                                {removed.then(|| view! { <span class="appBadge removed">{word("Удалено")}</span> })}
                                {disabled.then(|| view! { <span class="appBadge off">{word("Отключено")}</span> })}
                                {(!removed && !disabled && auto)
                                    .then(|| view! { <span class="appBadge auto">{word("Автозапуск")}</span> })}
                                {(!app.can_disable)
                                    .then(|| view! { <span class="appBadge sys">{word("Системное")}</span> })}
                            </div>
                            <div class="appSub">
                                {format!("{} · {}", word(catalog::category_key(&app.category)), app.description)}
                                {if app.size > 0 {
                                    format!(" · {}", human_size(app.size))
                                } else {
                                    String::new()
                                }}
                            </div>
                        </div>
                        <div class="appControls">
                            {(!app.url.is_empty()).then(|| {
                                let url = app.url.clone();
                                let href = app.url.clone();
                                view! {
                                    <a
                                        class="iconBtn ghBtn"
                                        href=href
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        title=state.trv("Открыть проект: {name}", &[("name", &app.name)])
                                        aria-label=state.trv("Открыть проект: {name}", &[("name", &app.name)])
                                        on:click=move |ev| {
                                            if bridge::is_tauri() {
                                                ev.prevent_default();
                                                bridge::open_external(&url);
                                            }
                                        }
                                    >
                                        <Icon name="github" size=16 />
                                    </a>
                                }
                            })}
                            {show_auto.then(|| {
                                view! {
                                    <button
                                        type="button"
                                        class=auto_class
                                        disabled=disabled
                                        title=auto_title
                                        on:click=move |_| toggle_autostart(state, app, auto)
                                    >
                                        <Icon name="power" size=13 />
                                        {word("Авто")}
                                    </button>
                                }
                            })}
                            {if removed {
                                view! {
                                    <button
                                        type="button"
                                        class="btn sm"
                                        on:click=move |_| install_app(state, app)
                                    >
                                        <Icon name="download" size=14 />
                                        {word("Установить")}
                                    </button>
                                }
                                .into_any()
                            } else if app.can_disable {
                                toggle(
                                    move || state.settings.with(|s| kind_of(s, app) != Kind::Disabled),
                                    move |on| set_enabled(state, app, on),
                                )
                            } else {
                                ().into_any()
                            }}
                            {(app.can_remove && !removed).then(|| {
                                view! {
                                    <button
                                        type="button"
                                        class="iconBtn danger"
                                        title=state.trv("Удалить «{name}»", &[("name", &app.name)])
                                        on:click=move |_| {
                                            remove_data.set(false);
                                            to_remove.set(Some(app.clone()));
                                        }
                                    >
                                        <Icon name="trash" size=16 />
                                    </button>
                                }
                            })}
                        </div>
                    </div>
                }
            })
            .collect_view();
        rows.into_any()
    };

    let dialog = move || {
        to_remove.get().map(|app| {
            let auto = state.settings.with(|s| s.apps.autostart.iter().any(|id| id == &app.id));
            let pause_note = if app.can_disable && auto {
                state.tr(" Автозапуск приостановится.")
            } else {
                String::new()
            };
            let app_for_confirm = app.clone();
            view! {
                <div class="overlay" on:click=move |_| to_remove.set(None)>
                    <div
                        class="dialog"
                        role="dialog"
                        aria-modal="true"
                        on:click=|ev| ev.stop_propagation()
                    >
                        <h3>{state.trv("Удалить «{name}»?", &[("name", &app.name)])}</h3>
                        <p>
                            {state.tr("Приложение пропадёт из дока, меню и поиска. В разделе «Приложения» оно останется в фильтре «Удалённые» с кнопкой «Установить».")}
                            {pause_note}
                        </p>
                        <label class="checkRow">
                            <input
                                type="checkbox"
                                prop:checked=move || remove_data.get()
                                on:change=move |ev| remove_data.set(event_target_checked(&ev))
                            />
                            <span>{state.tr("Удалить данные приложения (настройки и документы)")}</span>
                        </label>
                        <div class="dialogActions">
                            <button type="button" class="btn" on:click=move |_| to_remove.set(None)>
                                {state.tr("Отмена")}
                            </button>
                            <button
                                type="button"
                                class="btn danger"
                                on:click=move |_| {
                                    confirm_remove(state, app_for_confirm.clone(), remove_data.get_untracked());
                                    to_remove.set(None);
                                }
                            >
                                {state.tr("Удалить")}
                            </button>
                        </div>
                    </div>
                </div>
            }
        })
    };

    view! {
        {page_header(
            tr("Приложения"),
            tr("Отключайте, удаляйте и устанавливайте приложения, управляйте автозагрузкой."),
        )}
        <div class="appToolbar">
            <label class="search appSearch">
                <Icon name="search" size=15 />
                <input
                    prop:value=move || query.get()
                    on:input=move |ev| query.set(event_target_value(&ev))
                    on:keydown=move |ev: web_sys::KeyboardEvent| {
                        if ev.key() == "Escape" {
                            query.set(String::new());
                        }
                    }
                    placeholder=tr("Поиск по приложениям")
                    spellcheck="false"
                />
                {move || {
                    (!query.get().is_empty()).then(|| {
                        view! {
                            <button type="button" title=tr("Очистить") on:click=move |_| query.set(String::new())>
                                <Icon name="x" size=13 />
                            </button>
                        }
                    })
                }}
            </label>
            <button type="button" class="btn" on:click=move |_| restore_all(state)>
                <Icon name="rotate-ccw" size=15 />
                {tr("Восстановить стандартные")}
            </button>
        </div>
        <div class="chips">{chips}</div>
        <div class="card appListCard">{move || list_view()}</div>
        <div class="card">
            {row(
                tr("Запускать свёрнутым"),
                tr("Приложения с автозагрузкой стартуют, но окно не открывается — значок ждёт в доке."),
                toggle(
                    move || state.get(|s| s.apps.minimize_on_autostart),
                    move |v| state.upd(|s| s.apps.minimize_on_autostart = v),
                ),
            )}
        </div>
        {note(
            "package",
            Some(tr("Примеры приложений.")),
            tr("Сейчас здесь черновой список из прототипа RustonOS — он заменится финальным списком. Механика отключения, удаления, установки и автозагрузки останется той же."),
        )}
        {move || dialog()}

        <div class="card">
            {card_heading(tr("Приложения по умолчанию и запуск"))}
            {select_field(state, tr("Браузер по умолчанию"), tr("Чем открывать сайты."), |s| s.apps.default_browser.clone(), app_options(tr), |s, v| s.apps.default_browser = v)}
            {select_field(state, tr("Проводник по умолчанию"), tr("Чем открывать папки."), |s| s.apps.default_files.clone(), app_options(tr), |s, v| s.apps.default_files = v)}
            {select_field(state, tr("Терминал по умолчанию"), tr("Чем открывать консоль."), |s| s.apps.default_terminal.clone(), app_options(tr), |s, v| s.apps.default_terminal = v)}
            {select_field(state, tr("Редактор по умолчанию"), tr("Чем открывать код и текст."), |s| s.apps.default_editor.clone(), app_options(tr), |s, v| s.apps.default_editor = v)}
            {select_field(state, tr("Просмотрщик изображений"), tr("Чем открывать картинки."), |s| s.apps.default_viewer.clone(), app_options(tr), |s, v| s.apps.default_viewer = v)}
            {select_field(state, tr("Музыкальный проигрыватель"), tr("Чем открывать аудио."), |s| s.apps.default_music.clone(), app_options(tr), |s, v| s.apps.default_music = v)}
            {range(state, tr("Задержка автозапуска"), tr("Через сколько миллисекунд запускать приложения при входе."), |s| s.apps.start_delay_ms, 0, 10000, 500, " мс", |s, v| s.apps.start_delay_ms = v)}
            {flag(state, tr("Восстанавливать окна сессии"), tr("При следующем запуске открыть те же окна."), |s| s.apps.restore_session, |s, v| s.apps.restore_session = v)}
            {choice(state, tr("Недавних приложений"), tr("Сколько последних приложений показывать."), |s| s.apps.recent_limit.to_string(), vec![("3".to_owned(),"3".to_owned()),("6".to_owned(),"6".to_owned()),("9".to_owned(),"9".to_owned()),("12".to_owned(),"12".to_owned())], |s, v| s.apps.recent_limit = v.parse().unwrap_or(6))}
        </div>
    }
    .into_any()
}

fn app_options(tr: impl Fn(&str) -> String) -> Vec<(String, String)> {
    vec![
        ("firefox".to_owned(), tr("Firefox")),
        ("rustyfiles".to_owned(), tr("rustyfiles")),
        ("wezterm".to_owned(), tr("WezTerm")),
        ("powershell".to_owned(), tr("PowerShell")),
        ("rscode".to_owned(), tr("RSCode")),
        ("zed".to_owned(), tr("Zed")),
        ("lapce".to_owned(), tr("Lapce")),
        ("music-cli".to_owned(), tr("music-cli")),
        ("ruffle".to_owned(), tr("Ruffle")),
        ("kalker".to_owned(), tr("kalker")),
        ("skykeep".to_owned(), tr("Skykeep")),
        ("typst".to_owned(), tr("Typst")),
        ("rustdesk".to_owned(), tr("RustDesk")),
        ("clock".to_owned(), tr("Clock")),
    ]
}

fn human_size(bytes: i64) -> String {
    if bytes <= 0 {
        return String::new();
    }
    let units = ["Б", "КБ", "МБ", "ГБ", "ТБ"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < units.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, units[unit])
    } else {
        format!("{:.1} {}", value, units[unit]).replace(".0 ", " ")
    }
}
