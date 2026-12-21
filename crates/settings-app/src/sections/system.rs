//! Разделы «Рабочий стол», «Экран», «Звук», «Уведомления», «Дата и время»,
//! «Конфиденциальность».

use std::time::Duration;

use leptos::prelude::*;
use ruston_settings_core::regions::{
    date_parts, format_long_date, format_numeric_date, format_time, offset_label,
};
use ruston_settings_core::settings::{ClockFormat, DateFormat, FirstDay, PanelClock};

use crate::app::AppState;
use crate::bridge;
use crate::icons::Icon;
use crate::ui::{
    card_heading, note, page_header, row, segmented, segmented_dis, slider, slider_dis, toggle,
    toggle_dis,
};

fn clock_format_name(format: ClockFormat) -> &'static str {
    match format {
        ClockFormat::H24 => "24h",
        ClockFormat::H12 => "12h",
    }
}

fn date_format_name(format: DateFormat) -> &'static str {
    match format {
        DateFormat::Dmy => "dmy",
        DateFormat::DmyShort => "dmyShort",
        DateFormat::Ymd => "ymd",
    }
}

fn panel_clock_name(clock: PanelClock) -> &'static str {
    match clock {
        PanelClock::Datetime => "datetime",
        PanelClock::Time => "time",
        PanelClock::Date => "date",
    }
}

fn first_day_name(day: FirstDay) -> &'static str {
    match day {
        FirstDay::Mon => "mon",
        FirstDay::Sun => "sun",
    }
}

// ------------------------------------------------------------------ Рабочий стол

pub fn desktop(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    let count_options = (1..=6)
        .map(|n| (n.to_string(), n.to_string()))
        .collect::<Vec<_>>();
    let preview = move || {
        let count = state.settings.with(|s| s.desktop.workspaces);
        (1..=count)
            .map(|n| {
                view! {
                    <div class=if n == 1 { "wsTile on" } else { "wsTile" }>
                        <b>{state.trv("Стол {n}", &[("n", &n.to_string())])}</b>
                        {(n == 1).then(|| view! { <span class="wsDot"></span> })}
                        <i></i>
                    </div>
                }
            })
            .collect_view()
    };
    view! {
        {page_header(
            tr("Рабочий стол"),
            tr("Рабочие столы и поведение оболочки RustonOS."),
        )}
        <div class="card">
            {row(
                tr("Количество рабочих столов"),
                tr("От 1 до 6. Сейчас в оболочке жёстко закреплено три."),
                segmented(
                    move || state.get(|s| s.desktop.workspaces).to_string(),
                    count_options,
                    move |value| {
                        if let Ok(v) = value.parse::<i32>() {
                            state.upd(|s| s.desktop.workspaces = v.clamp(1, 6));
                        }
                    },
                ),
            )}
            <div class="block">
                <div class="blockTitle">{tr("Предпросмотр")}</div>
                <div class="wsPreview">{move || preview()}</div>
            </div>
            {row(
                tr("Ярлыки на рабочем столе"),
                tr("Показывать «Домашняя», «Документы» и «Корзина» поверх обоев."),
                toggle(
                    move || state.get(|s| s.desktop.show_shortcuts),
                    move |v| state.upd(|s| s.desktop.show_shortcuts = v),
                ),
            )}
            {row(
                tr("Двойной клик по заголовку окна"),
                tr("Что делать с окном при двойном клике по его шапке."),
                segmented(
                    move || {
                        match state.get(|s| s.desktop.double_click_title) {
                            ruston_settings_core::settings::DoubleClickTitle::Maximize => "maximize",
                            ruston_settings_core::settings::DoubleClickTitle::Minimize => "minimize",
                        }
                        .to_owned()
                    },
                    vec![
                        ("maximize".to_owned(), tr("Развернуть")),
                        ("minimize".to_owned(), tr("Свернуть")),
                    ],
                    move |value| {
                        state.upd(|s| {
                            s.desktop.double_click_title = if value == "minimize" {
                                ruston_settings_core::settings::DoubleClickTitle::Minimize
                            } else {
                                ruston_settings_core::settings::DoubleClickTitle::Maximize
                            };
                        });
                    },
                ),
            )}
            {row(
                tr("Запоминать открытые окна"),
                tr("При следующем входе открыть те же приложения и окна."),
                toggle(
                    move || state.get(|s| s.desktop.remember_windows),
                    move |v| state.upd(|s| s.desktop.remember_windows = v),
                ),
            )}
            {row(
                tr("Анимация окон"),
                tr("Плавное открытие, закрытие и переключение окон."),
                toggle(
                    move || state.get(|s| s.desktop.window_animations),
                    move |v| state.upd(|s| s.desktop.window_animations = v),
                ),
            )}
        </div>
        {note(
            "layout-grid",
            Some(tr("Общий профиль настроек.")),
            tr("Значения сохраняются в профиль пользователя RustonOS и подхватываются оболочкой при следующем входе."),
        )}
    }
    .into_any()
}

// ------------------------------------------------------------------------ Экран

pub fn display(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    view! {
        {page_header(tr("Экран"), tr("Яркость и комфорт для глаз."))}
        <div class="card">
            {row(
                tr("Яркость"),
                tr("В этом окне применяется сразу. В RustonOS управляет подсветкой экрана."),
                view! {
                    <div class="sliderWithValue">
                        {slider(
                            move || state.get(|s| s.display.brightness),
                            20, 100, 1,
                            tr("Яркость"),
                            move |v| state.upd(|s| s.display.brightness = v),
                        )}
                        <span class="value">{move || format!("{}%", state.settings.with(|s| s.display.brightness))}</span>
                    </div>
                }.into_any(),
            )}
            {row(
                tr("Ночной свет"),
                tr("Тёплые цвета вечером — меньше синего света."),
                toggle(
                    move || state.get(|s| s.display.night_light),
                    move |v| state.upd(|s| s.display.night_light = v),
                ),
            )}
            <div class=move || if state.settings.with(|s| s.display.night_light) { "row" } else { "row dim" }>
                <div class="rowText">
                    <div class="rowTitle">{tr("Интенсивность ночного света")}</div>
                    <div class="rowSub">{tr("Насколько тёплым будет оттенок экрана.")}</div>
                </div>
                <div class="rowControl">
                    <div class="sliderWithValue">
                        {slider_dis(
                            move || state.get(|s| s.display.night_warmth),
                            10, 40, 2,
                            tr("Интенсивность ночного света"),
                            move || !state.get(|s| s.display.night_light),
                            move |v| state.upd(|s| s.display.night_warmth = v),
                        )}
                        <span class="value">{move || format!("{}%", state.settings.with(|s| s.display.night_warmth))}</span>
                    </div>
                </div>
            </div>
        </div>
        {note(
            "sun",
            Some(tr("Как это работает.")),
            tr("В прототипе яркость и ночной свет применяются к окну настроек как фильтр. В дистрибутиве RustonOS они управляют подсветкой дисплея и цветовой температурой."),
        )}
    }
    .into_any()
}

// ------------------------------------------------------------------------- Звук

pub fn sound(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    view! {
        {page_header(tr("Звук"), tr("Громкость и звук интерфейса."))}
        <div class="card">
            <div class=move || if state.settings.with(|s| s.sound.muted) { "row dim" } else { "row" }>
                <div class="rowText">
                    <div class="rowTitle">{tr("Общая громкость")}</div>
                    <div class="rowSub">
                        {move || {
                            if state.settings.with(|s| s.sound.muted) {
                                state.tr("Звук выключен — громкость запомнена.")
                            } else {
                                state.tr("Основной уровень звука RustonOS.")
                            }
                        }}
                    </div>
                </div>
                <div class="rowControl">
                    <div class="sliderWithValue">
                        {slider_dis(
                            move || state.get(|s| s.sound.volume),
                            0, 100, 1,
                            tr("Общая громкость"),
                            move || state.get(|s| s.sound.muted),
                            move |v| state.upd(|s| s.sound.volume = v),
                        )}
                        <span class="value">{move || format!("{}%", state.settings.with(|s| s.sound.volume))}</span>
                    </div>
                </div>
            </div>
            <div class="row">
                <div class="rowText">
                    <div class="rowTitle">{tr("Без звука")}</div>
                    <div class="rowSub">
                        {move || {
                            if state.settings.with(|s| s.sound.muted) {
                                state.tr("Звук отключён.")
                            } else {
                                state.tr("Mute — громкость при этом не сбрасывается.")
                            }
                        }}
                    </div>
                </div>
                <div class="rowControl">
                    <span class=move || {
                        if state.settings.with(|s| s.sound.muted) { "iconBadge hot" } else { "iconBadge" }
                    }>
                        {move || {
                            let name = if state.settings.with(|s| s.sound.muted) { "x" } else { "volume" };
                            view! { <Icon name=name size=16 /> }
                        }}
                    </span>
                    {toggle(
                        move || state.get(|s| s.sound.muted),
                        move |v| state.upd(|s| s.sound.muted = v),
                    )}
                </div>
            </div>
        </div>

        <div class="card">
            {card_heading(tr("Звуки интерфейса"))}
            {row(
                tr("Звуковые сигналы"),
                tr("Щелчки, уведомления и сигналы ошибок в оболочке."),
                toggle(
                    move || state.get(|s| s.sound.ui_sounds),
                    move |v| state.upd(|s| s.sound.ui_sounds = v),
                ),
            )}
            <div class=move || if state.settings.with(|s| s.sound.ui_sounds) { "row" } else { "row dim" }>
                <div class="rowText">
                    <div class="rowTitle">{tr("Громкость звуков интерфейса")}</div>
                    <div class="rowSub">{tr("Отдельный уровень для сигналов оболочки.")}</div>
                </div>
                <div class="rowControl">
                    <div class="sliderWithValue">
                        {slider_dis(
                            move || state.get(|s| s.sound.ui_volume),
                            0, 100, 1,
                            tr("Громкость звуков интерфейса"),
                            move || !state.get(|s| s.sound.ui_sounds),
                            move |v| state.upd(|s| s.sound.ui_volume = v),
                        )}
                        <span class="value">{move || format!("{}%", state.settings.with(|s| s.sound.ui_volume))}</span>
                    </div>
                </div>
            </div>
        </div>

        {note(
            "volume",
            Some(tr("В RustonOS.")),
            tr("Громкость применяется к устройству вывода по умолчанию — PipeWire, PulseAudio или ALSA."),
        )}
    }
    .into_any()
}

// ----------------------------------------------------------------- Уведомления

pub fn notifications(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    let durations = vec![
        ("2".to_owned(), tr("2 с")),
        ("4".to_owned(), tr("4 с")),
        ("6".to_owned(), tr("6 с")),
    ];
    let limits = vec![
        ("10".to_owned(), "10".to_owned()),
        ("50".to_owned(), "50".to_owned()),
        ("100".to_owned(), "100".to_owned()),
    ];
    view! {
        {page_header(
            tr("Уведомления"),
            tr("Всплывающие сообщения, звук и история центра уведомлений."),
        )}
        <div class="card">
            {row(
                tr("Всплывающие уведомления"),
                tr("Показывать тосты в правом нижнем углу."),
                toggle(
                    move || state.get(|s| s.notifications.toasts),
                    move |v| state.upd(|s| s.notifications.toasts = v),
                ),
            )}
            <div class=move || if state.settings.with(|s| s.notifications.toasts) { "row" } else { "row dim" }>
                <div class="rowText">
                    <div class="rowTitle">{tr("Длительность уведомлений")}</div>
                    <div class="rowSub">{tr("Сколько секунд тост остаётся на экране.")}</div>
                </div>
                <div class="rowControl">
                    {segmented_dis(
                        move || state.get(|s| s.notifications.toast_duration).to_string(),
                        durations,
                        move || !state.get(|s| s.notifications.toasts),
                        move |value| {
                            if let Ok(v) = value.parse::<i32>() {
                                state.upd(|s| s.notifications.toast_duration = v);
                            }
                        },
                    )}
                </div>
            </div>
            <div class=move || if state.settings.with(|s| s.notifications.dnd) { "row dim" } else { "row" }>
                <div class="rowText">
                    <div class="rowTitle">{tr("Звук уведомлений")}</div>
                    <div class="rowSub">{tr("Короткий сигнал при новом уведомлении.")}</div>
                </div>
                <div class="rowControl">
                    {toggle_dis(
                        move || state.get(|s| s.notifications.sound && !s.notifications.dnd),
                        move || state.get(|s| s.notifications.dnd),
                        move |v| state.upd(|s| s.notifications.sound = v),
                    )}
                </div>
            </div>
            {row(
                tr("Не беспокоить"),
                tr("Скрывает всплывающие уведомления и звуки, но копит историю."),
                toggle(
                    move || state.get(|s| s.notifications.dnd),
                    move |v| state.upd(|s| s.notifications.dnd = v),
                ),
            )}
            {row(
                tr("Счётчик непрочитанных"),
                tr("Точка на колокольчике в верхней панели, пока есть новые уведомления."),
                toggle(
                    move || state.get(|s| s.notifications.badge),
                    move |v| state.upd(|s| s.notifications.badge = v),
                ),
            )}
            {row(
                tr("История уведомлений"),
                tr("Сколько последних уведомлений хранить в колокольчике."),
                segmented(
                    move || state.get(|s| s.notifications.history_limit).to_string(),
                    limits,
                    move |value| {
                        if let Ok(v) = value.parse::<i32>() {
                            state.upd(|s| s.notifications.history_limit = v);
                        }
                    },
                ),
            )}
        </div>
        {note(
            "bell",
            Some(tr("В RustonOS.")),
            tr("Настройки действуют на центр уведомлений верхней панели: колокольчик, тосты и счётчик непрочитанных."),
        )}
    }
    .into_any()
}

// --------------------------------------------------------------- Дата и время

pub fn date_time(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    let now = RwSignal::new(bridge::now_ms());
    // Тикер живёт, пока раздел смонтирован: StoredValue освобождает IntervalHandle
    // при удалении раздела, и интервал останавливается.
    if let Ok(handle) = set_interval_with_handle(
        move || now.set(bridge::now_ms()),
        Duration::from_millis(1000),
    ) {
        let _keep = StoredValue::new(handle);
    }

    let snapshot = move || {
        let at = now.get();
        let (zone, format, seconds, date_format, lang) = state.settings.with(|s| {
            (
                if s.region.city.is_empty() {
                    None
                } else {
                    Some(s.region.city.clone())
                },
                s.date_time.format,
                s.date_time.seconds,
                s.date_time.date_format,
                s.language,
            )
        });
        let offset = bridge::system_offset_min();
        let parts = date_parts(zone.as_deref(), at, offset);
        let time = format_time(&parts, format == ClockFormat::H12, seconds);
        let long_date = format_long_date(&parts, lang);
        let numeric = format_numeric_date(
            &parts,
            match date_format {
                DateFormat::Dmy => "dmy",
                DateFormat::DmyShort => "dmyShort",
                DateFormat::Ymd => "ymd",
            },
        );
        (time, long_date, numeric, offset, zone)
    };

    let timezone_pill = move || {
        let (zone, offset_min) = state.settings.with(|s| {
            (
                if s.region.city.is_empty() {
                    None
                } else {
                    Some(s.region.city.clone())
                },
                s.language,
            )
        });
        let _ = offset_min;
        let mut label = state.tr("Авто");
        if let Some(zone_id) = zone.as_deref() {
            if let Some(city) = ruston_settings_core::regions::city_by_id(zone_id) {
                label = format!(
                    "{} · {}",
                    city.city,
                    offset_label(Some(zone_id), now.get(), bridge::system_offset_min())
                );
            }
        }
        label
    };

    view! {
        {page_header(
            tr("Дата и время"),
            tr("Формат часов, дата и синхронизация времени."),
        )}
        <div class="card clockCard">
            <div class="clockTime">{move || snapshot().0}</div>
            <div class="clockDate">
                {move || {
                    let (_, long_date, _, _, _) = snapshot();
                    format!(
                        "{long_date} · {}",
                        if state.settings.with(|s| s.date_time.format == ClockFormat::H24) {
                            state.tr("24-часовой формат")
                        } else {
                            state.tr("12-часовой формат")
                        }
                    )
                }}
            </div>
            <div class="clockNumeric">{move || snapshot().2}</div>
        </div>
        <div class="card">
            {row(
                tr("Формат времени"),
                tr("На верхней панели и в часах."),
                segmented(
                    move || clock_format_name(state.get(|s| s.date_time.format)).to_owned(),
                    vec![("24h".to_owned(), tr("24 ч")), ("12h".to_owned(), tr("12 ч"))],
                    move |value| {
                        state.upd(|s| {
                            s.date_time.format = if value == "12h" { ClockFormat::H12 } else { ClockFormat::H24 };
                        });
                    },
                ),
            )}
            {row(
                tr("Секунды в часах"),
                tr("Показывать секунды рядом с минутами."),
                toggle(
                    move || state.get(|s| s.date_time.seconds),
                    move |v| state.upd(|s| s.date_time.seconds = v),
                ),
            )}
            {row(
                tr("Формат даты"),
                tr("Как записывать дату в календаре и документах."),
                segmented(
                    move || date_format_name(state.get(|s| s.date_time.date_format)).to_owned(),
                    vec![
                        ("dmy".to_owned(), "ДД.ММ.ГГГГ".to_owned()),
                        ("dmyShort".to_owned(), "ДД.ММ".to_owned()),
                        ("ymd".to_owned(), "ГГГГ-ММ-ДД".to_owned()),
                    ],
                    move |value| {
                        state.upd(|s| {
                            s.date_time.date_format = match value.as_str() {
                                "dmyShort" => DateFormat::DmyShort,
                                "ymd" => DateFormat::Ymd,
                                _ => DateFormat::Dmy,
                            };
                        });
                    },
                ),
            )}
            {row(
                tr("Что показывать в верхней панели"),
                tr("Содержимое часов и даты в шапке рабочего стола."),
                segmented(
                    move || panel_clock_name(state.get(|s| s.date_time.panel_clock)).to_owned(),
                    vec![
                        ("datetime".to_owned(), tr("Дата и время")),
                        ("time".to_owned(), tr("Время")),
                        ("date".to_owned(), tr("Дата")),
                    ],
                    move |value| {
                        state.upd(|s| {
                            s.date_time.panel_clock = match value.as_str() {
                                "time" => PanelClock::Time,
                                "date" => PanelClock::Date,
                                _ => PanelClock::Datetime,
                            };
                        });
                    },
                ),
            )}
            {row(
                tr("Первый день недели"),
                tr("Влияет на календарь и сетку недели."),
                segmented(
                    move || first_day_name(state.get(|s| s.date_time.first_day)).to_owned(),
                    vec![
                        ("mon".to_owned(), tr("Понедельник")),
                        ("sun".to_owned(), tr("Воскресенье")),
                    ],
                    move |value| {
                        state.upd(|s| {
                            s.date_time.first_day = if value == "sun" { FirstDay::Sun } else { FirstDay::Mon };
                        });
                    },
                ),
            )}
            {row(
                tr("Часовой пояс"),
                tr("Синхронизируется по сети."),
                view! { <span class="pill">{move || timezone_pill()}</span> }.into_any(),
            )}
            {row(
                tr("Синхронизация времени (NTP)"),
                tr("Автоматически сверять системные часы с сервером времени."),
                toggle(
                    move || state.get(|s| s.date_time.ntp),
                    move |v| state.upd(|s| s.date_time.ntp = v),
                ),
            )}
        </div>
        {note(
            "clock",
            Some(tr("Часы RustonOS.")),
            tr("Формат времени и даты сразу влияет на часы в верхней панели, виджет «Часы» и календарь."),
        )}
    }
    .into_any()
}

// ------------------------------------------------------------ Конфиденциальность

pub fn privacy(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    let limits = vec![
        ("20".to_owned(), "20".to_owned()),
        ("40".to_owned(), "40".to_owned()),
        ("80".to_owned(), "80".to_owned()),
    ];
    view! {
        {page_header(
            tr("Конфиденциальность"),
            tr("Что хранится на устройстве и как долго."),
        )}
        <div class="card">
            {card_heading(tr("Буфер обмена"))}
            {row(
                tr("История Clipboard"),
                tr("RustonOS помнит последние скопированные тексты."),
                toggle(
                    move || state.get(|s| s.privacy.clipboard_history),
                    move |v| state.upd(|s| s.privacy.clipboard_history = v),
                ),
            )}
            <div class=move || if state.settings.with(|s| s.privacy.clipboard_history) { "row" } else { "row dim" }>
                <div class="rowText">
                    <div class="rowTitle">{tr("Лимит записей Clipboard")}</div>
                    <div class="rowSub">{tr("Сколько последних записей хранить в буфере.")}</div>
                </div>
                <div class="rowControl">
                    {segmented_dis(
                        move || state.get(|s| s.privacy.clipboard_limit).to_string(),
                        limits,
                        move || !state.get(|s| s.privacy.clipboard_history),
                        move |value| {
                            if let Ok(v) = value.parse::<i32>() {
                                state.upd(|s| s.privacy.clipboard_limit = v);
                            }
                        },
                    )}
                </div>
            </div>
            <div class=move || if state.settings.with(|s| s.privacy.clipboard_history) { "row" } else { "row dim" }>
                <div class="rowText">
                    <div class="rowTitle">{tr("Очищать буфер при выходе")}</div>
                    <div class="rowSub">
                        {tr("Удалять скопированный текст из системного буфера при завершении сеанса.")}
                    </div>
                </div>
                <div class="rowControl">
                    {toggle_dis(
                        move || state.get(|s| s.privacy.clear_clipboard_on_exit),
                        move || !state.get(|s| s.privacy.clipboard_history),
                        move |v| state.upd(|s| s.privacy.clear_clipboard_on_exit = v),
                    )}
                </div>
            </div>
        </div>
        {note(
            "lock",
            Some(tr("Данные остаются на устройстве.")),
            tr("Ruston Settings ничего не отправляет в сеть: настройки лежат в локальном файле, телеметрия не собирается."),
        )}
    }
    .into_any()
}
