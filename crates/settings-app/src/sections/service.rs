//! Разделы «О системе» и «Резервная копия».

use leptos::prelude::*;
use ruston_settings_core::settings::Settings;
use wasm_bindgen_futures::spawn_local;

use crate::app::AppState;
use crate::bridge;
use crate::icons::Icon;
use crate::sections::extra::backup_settings;
use crate::ui::{card_heading, page_header, row};

pub fn about(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    let reset_confirm = RwSignal::new(false);
    let info = state.info.get_untracked();
    let (os, cores, hostname, version) = match info {
        Some(i) => (
            format!("{} · {}", i.os, i.arch),
            i.cpus.to_string(),
            i.hostname,
            i.app_version,
        ),
        None => ("…".into(), "…".into(), "…".into(), "0.1.0".into()),
    };
    let settings_path = state
        .info
        .get_untracked()
        .map(|i| i.settings_path)
        .unwrap_or_default();
    let cores_text = state.trv("{n} логических ядер", &[("n", &cores)]);
    let facts = [
        (tr("Операционная система"), os),
        (tr("Процессор"), cores_text),
        (tr("Компьютер"), hostname),
        (tr("Оболочка"), "RustonOS 0.1 alpha".to_owned()),
        (tr("Приложение"), format!("Ruston Settings {version}")),
        (tr("Сборка"), "Tauri 2 · Rust + WASM".to_owned()),
    ];
    let fact_views = facts
        .into_iter()
        .map(|(label, value)| {
            view! {
                <div class="fact">
                    <span>{label}</span>
                    <b>{value}</b>
                </div>
            }
        })
        .collect_view();

    view! {
        {page_header(
            tr("О системе"),
            tr("Версия RustonOS, окружение и путь к файлу настроек."),
        )}
        <div class="card">
            <div class="hero">
                <div class="heroIcon">
                    <img src="./assets/icon.png" alt="" />
                </div>
                <div>
                    <h2>"RustonOS " <span class="ver">"alpha 0.1"</span></h2>
                    <div class="tag">"Fast. Native. Intelligent."</div>
                    <div class="tag" style="margin-top: 5px;">
                        {tr("Ruston Settings — системные настройки оболочки.")}
                    </div>
                </div>
            </div>
        </div>
        <div class="card">
            <div class="facts">{fact_views}</div>
        </div>
        {move || {
            state.embedded.then(|| {
                let info = state.setup_info.get();
                let lang = state.lang.get();
                let summary = match info {
                    Some(i) => {
                        let key = match i.preset.as_str() {
                            "minimal" => "Минимум",
                            "comfort" => "Комфорт",
                            "all" => "Всё",
                            _ => "Свой набор",
                        };
                        let preset = ruston_settings_core::translate(lang, key);
                        state.trv(
                            "Установлено приложений: {n} из {total} · {preset}",
                            &[
                                ("n", &i.installed.to_string()),
                                ("total", &i.total.to_string()),
                                ("preset", &preset),
                            ],
                        )
                    }
                    None => state.tr(
                        "Управление набором приложений и повторный запуск мастера настройки RustonOS.",
                    ),
                };
                view! {
                    <div class="card">
                        {card_heading(state.tr("Система RustonOS"))}
                        <div class="block">
                            <div class="blockTitle">{state.tr("Приложения и мастер настройки")}</div>
                            <p class="setupSummary">{summary}</p>
                            <div class="setupActions">
                                <button
                                    type="button"
                                    class="btn"
                                    on:click=move |_| bridge::post_setup("apps")
                                >
                                    <Icon name="layout-grid" size=15 />
                                    {state.tr("Изменить набор приложений")}
                                </button>
                                <button
                                    type="button"
                                    class="btn"
                                    on:click=move |_| bridge::post_setup("full")
                                >
                                    <Icon name="rotate-ccw" size=15 />
                                    {state.tr("Пройти приветствие заново")}
                                </button>
                            </div>
                            <p class="setupSummary setupResetHint">
                                {state.tr("Сброс системы удалит все настройки, документы, историю, обои, шрифты и данные приложений и запустит мастер Welcome с нуля.")}
                            </p>
                            <div class="setupActions">
                                <button
                                    type="button"
                                    class="btn danger"
                                    on:click=move |_| reset_confirm.set(true)
                                >
                                    <Icon name="trash" size=15 />
                                    {state.tr("Сбросить систему")}
                                </button>
                            </div>
                        </div>
                    </div>
                    {move || {
                        reset_confirm.get().then(|| {
                            view! {
                                <div
                                    class="overlay"
                                    on:click=move |_| reset_confirm.set(false)
                                >
                                    <div
                                        class="dialog"
                                        role="dialog"
                                        aria-modal="true"
                                        on:click=|ev| ev.stop_propagation()
                                    >
                                        <h3>{state.tr("Переустановить систему?")}</h3>
                                        <p>
                                            {state.tr("Все настройки, документы, история, обои, шрифты и данные приложений будут удалены. RustonOS запустит мастер Welcome заново, как после первой установки.")}
                                        </p>
                                        <div class="dialogActions">
                                            <button
                                                type="button"
                                                class="btn"
                                                on:click=move |_| reset_confirm.set(false)
                                            >
                                                {state.tr("Отмена")}
                                            </button>
                                            <button
                                                type="button"
                                                class="btn danger"
                                                on:click=move |_| bridge::post_reset()
                                            >
                                                {state.tr("Сбросить и переустановить")}
                                            </button>
                                        </div>
                                    </div>
                                </div>
                            }
                        })
                    }}
                }
            })
        }}
        <div class="card">
            <div class="block">
                <div class="blockTitle">{tr("Файл настроек")}</div>
                <div class="pathBox">{settings_path}</div>
            </div>
        </div>
    }
    .into_any()
}

pub fn backup(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    let busy = RwSignal::new(String::new());
    let confirm = RwSignal::new(false);

    let on_export = move |_: web_sys::MouseEvent| {
        if !busy.get_untracked().is_empty() {
            return;
        }
        busy.set("export".into());
        spawn_local(async move {
            let settings = state.settings.get_untracked();
            match bridge::export_settings(&settings).await {
                Ok(path) => state.notify(
                    state.trv("Копия сохранена: {path}", &[("path", &path)]),
                    false,
                ),
                Err(err) => state.notify(
                    state.trv("Не удалось сохранить копию: {e}", &[("e", &err)]),
                    true,
                ),
            }
            busy.set(String::new());
        });
    };

    let on_import = move |_: web_sys::MouseEvent| {
        if !busy.get_untracked().is_empty() {
            return;
        }
        busy.set("import".into());
        spawn_local(async move {
            match bridge::import_settings().await {
                Ok(value) => {
                    let next = ruston_settings_core::settings::sanitize(&value);
                    state.lang.set(next.language);
                    state.settings.set(next);
                    state.notify(
                        state.tr("Настройки импортированы из ruston-settings-backup.json"),
                        false,
                    );
                }
                Err(err) => state.notify(state.trv("Импорт не удался: {e}", &[("e", &err)]), true),
            }
            busy.set(String::new());
        });
    };

    let on_reset = move |_: web_sys::MouseEvent| {
        let defaults = Settings::default();
        state.lang.set(defaults.language);
        state.settings.set(defaults);
        confirm.set(false);
        state.notify(
            state.tr("Настройки сброшены к значениям по умолчанию"),
            false,
        );
    };

    let dialog = move || {
        confirm.get().then(|| {
            view! {
                <div class="overlay" on:click=move |_| confirm.set(false)>
                    <div
                        class="dialog"
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby="reset-title"
                        on:click=|ev| ev.stop_propagation()
                    >
                        <h3 id="reset-title">{state.tr("Сбросить все настройки?")}</h3>
                        <p>
                            {state.tr("Все разделы вернутся к значениям по умолчанию: тёмная тема, акцент «Закат», громкость 65%, яркость 100%. Действие нельзя отменить.")}
                        </p>
                        <div class="dialogActions">
                            <button type="button" class="btn" on:click=move |_| confirm.set(false)>
                                {state.tr("Отмена")}
                            </button>
                            <button type="button" class="btn danger" on:click=on_reset>
                                {state.tr("Сбросить")}
                            </button>
                        </div>
                    </div>
                </div>
            }
        })
    };

    view! {
        {page_header(
            tr("Резервная копия"),
            tr("Экспорт, импорт и сброс настроек RustonOS."),
        )}
        {backup_settings(state)}
        <div class="card">
            {row(
                tr("Экспорт настроек"),
                tr("Сохранит файл ruston-settings-backup.json в папку «Загрузки»."),
                view! {
                    <button
                        type="button"
                        class="btn"
                        disabled=move || !busy.get().is_empty()
                        on:click=on_export
                    >
                        <Icon name="download" size=15 />
                        {move || if busy.get() == "export" { state.tr("Сохранение…") } else { state.tr("Экспорт") }}
                    </button>
                }
                .into_any(),
            )}
            {row(
                tr("Импорт настроек"),
                tr("Прочитает ruston-settings-backup.json из папки «Загрузки» и заменит текущие настройки."),
                view! {
                    <button
                        type="button"
                        class="btn"
                        disabled=move || !busy.get().is_empty()
                        on:click=on_import
                    >
                        <Icon name="upload" size=15 />
                        {move || if busy.get() == "import" { state.tr("Импорт…") } else { state.tr("Импорт") }}
                    </button>
                }
                .into_any(),
            )}
            {row(
                tr("Сброс настроек"),
                tr("Вернёт все значения по умолчанию. Документы и данные приложений не затрагиваются."),
                view! {
                    <button type="button" class="btn danger" on:click=move |_| confirm.set(true)>
                        <Icon name="rotate-ccw" size=15 />
                        {tr("Сбросить…")}
                    </button>
                }
                .into_any(),
            )}
        </div>
        {move || dialog()}
    }
    .into_any()
}
