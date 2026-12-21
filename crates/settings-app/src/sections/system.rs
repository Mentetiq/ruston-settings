//! Разделы «Рабочий стол», «Экран», «Звук», «Уведомления», «Дата и время»,
//! «Конфиденциальность».

use std::time::Duration;

use crate::fields::{choice, flag, range, select_field, text_field};
use leptos::prelude::*;
use ruston_settings_core::regions::{
    date_parts, format_long_date, format_numeric_date, format_time, offset_label,
};
use ruston_settings_core::settings::{
    BadgeStyle, CalendarView, ClockFormat, ColorFilter, DateFormat, EqPreset, FirstDay,
    HotCornerAction, MonitorLayout, PanelClock, ScreensaverStyle, ShortcutSide, SoundTheme,
    ToastAnimation, ToastPosition,
};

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

        <div class="card">
            {card_heading(tr("Оболочка и жесты"))}
            {choice(
                state,
                tr("Сторона ярлыков"),
                tr("Где показывать «Домашняя», «Документы» и «Корзина»."),
                |s| match s.desktop.shortcut_side {
                    ShortcutSide::Left => "left",
                    ShortcutSide::Right => "right",
                }
                .to_owned(),
                vec![("left".to_owned(), tr("Слева")), ("right".to_owned(), tr("Справа"))],
                |s, v| s.desktop.shortcut_side = if v == "right" { ShortcutSide::Right } else { ShortcutSide::Left },
            )}
            {flag(state, tr("Открывать ярлыки одним кликом"), tr("Иначе требуется двойной клик."), |s| s.desktop.shortcuts_single_click, |s, v| s.desktop.shortcuts_single_click = v)}
            {flag(state, tr("Фокус следует за мышью"), tr("Окно под курсором становится активным."), |s| s.desktop.focus_follows_mouse, |s, v| s.desktop.focus_follows_mouse = v)}
            {flag(state, tr("Колесо мыши переключает столы"), tr("Прокрутка на рабочем столе меняет рабочий стол."), |s| s.desktop.scroll_switch, |s, v| s.desktop.scroll_switch = v)}
            {flag(state, tr("Прилипание к краям"), tr("Притягивать окна к краям экрана."), |s| s.desktop.edge_snap, |s, v| s.desktop.edge_snap = v)}
            {flag(state, tr("Активные углы"), tr("Действия при наведении на углы экрана."), |s| s.desktop.hot_corners, |s, v| s.desktop.hot_corners = v)}
            {choice(state, tr("Верхний левый угол"), tr("Действие горячего угла."), |s| hot_name(s.desktop.hot_corner_tl), hot_options(&tr), |s, v| s.desktop.hot_corner_tl = hot_of(&v))}
            {choice(state, tr("Верхний правый угол"), tr("Действие горячего угла."), |s| hot_name(s.desktop.hot_corner_tr), hot_options(&tr), |s, v| s.desktop.hot_corner_tr = hot_of(&v))}
            {choice(state, tr("Нижний левый угол"), tr("Действие горячего угла."), |s| hot_name(s.desktop.hot_corner_bl), hot_options(&tr), |s, v| s.desktop.hot_corner_bl = hot_of(&v))}
            {choice(state, tr("Нижний правый угол"), tr("Действие горячего угла."), |s| hot_name(s.desktop.hot_corner_br), hot_options(&tr), |s, v| s.desktop.hot_corner_br = hot_of(&v))}
        </div>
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

        <div class="card">
            {card_heading(tr("Цвет и изображение"))}
            {range(state, tr("Контраст"), tr("50–150 %."), |s| s.display.contrast, 50, 150, 5, "%", |s, v| s.display.contrast = v)}
            {range(state, tr("Насыщенность"), tr("0–150 %."), |s| s.display.saturation, 0, 150, 5, "%", |s, v| s.display.saturation = v)}
            {range(state, tr("Гамма"), tr("60–140 %."), |s| s.display.gamma, 60, 140, 5, "%", |s, v| s.display.gamma = v)}
            {choice(
                state,
                tr("Цветовой фильтр"),
                tr("Коррекция для дальтонизма или чёрно-белый экран."),
                |s| filter_name(s.display.color_filter),
                vec![
                    ("none".to_owned(), tr("Нет")),
                    ("grayscale".to_owned(), tr("Ч/Б")),
                    ("protanopia".to_owned(), tr("Протанопия")),
                    ("deuteranopia".to_owned(), tr("Дейтеранопия")),
                    ("tritanopia".to_owned(), tr("Тританопия")),
                    ("invert".to_owned(), tr("Инверсия")),
                ],
                |s, v| s.display.color_filter = filter_of(&v),
            )}
            {flag(state, tr("Ночной свет по расписанию"), tr("Включать тёплый оттенок по времени."), |s| s.display.night_schedule, |s, v| s.display.night_schedule = v)}
            {text_field(state, tr("Начало ночного света"), tr("Время в формате ЧЧ:ММ."), |s| s.display.night_start.clone(), "20:00", |s, v| s.display.night_start = v)}
            {text_field(state, tr("Конец ночного света"), tr("Время в формате ЧЧ:ММ."), |s| s.display.night_end.clone(), "07:00", |s, v| s.display.night_end = v)}
        </div>
        <div class="card">
            {card_heading(tr("Монитор и заставка"))}
            {choice(state, tr("Масштаб интерфейса"), tr("100–200 %.", ), |s| s.display.scale.to_string(), vec![("100".to_owned(),"100 %".to_owned()),("125".to_owned(),"125 %".to_owned()),("150".to_owned(),"150 %".to_owned()),("175".to_owned(),"175 %".to_owned()),("200".to_owned(),"200 %".to_owned())], |s, v| s.display.scale = v.parse().unwrap_or(100))}
            {choice(state, tr("Частота обновления"), tr("Герцы, если поддерживает монитор."), |s| s.display.refresh_rate.to_string(), vec![("60".to_owned(),"60 Гц".to_owned()),("90".to_owned(),"90 Гц".to_owned()),("120".to_owned(),"120 Гц".to_owned()),("144".to_owned(),"144 Гц".to_owned()),("165".to_owned(),"165 Гц".to_owned()),("240".to_owned(),"240 Гц".to_owned())], |s, v| s.display.refresh_rate = v.parse().unwrap_or(60))}
            {flag(state, tr("HDR"), tr("Расширенный динамический диапазон (если поддерживается)."), |s| s.display.hdr, |s, v| s.display.hdr = v)}
            {flag(state, tr("Адаптивная яркость"), tr("Подстраивать яркость под окружение."), |s| s.display.adaptive_brightness, |s, v| s.display.adaptive_brightness = v)}
            {choice(
                state,
                tr("Режим мониторов"),
                tr("Как работать с несколькими мониторами."),
                |s| layout_name(s.display.monitor_layout),
                vec![
                    ("extend".to_owned(), tr("Расширить")),
                    ("duplicate".to_owned(), tr("Дублировать")),
                    ("secondonly".to_owned(), tr("Только второй")),
                ],
                |s, v| s.display.monitor_layout = layout_of(&v),
            )}
            {flag(state, tr("Заставка"), tr("Показывать заставку при бездействии."), |s| s.display.screensaver, |s, v| s.display.screensaver = v)}
            {choice(state, tr("Таймаут заставки"), tr("Через сколько минут бездействия."), |s| s.display.screensaver_timeout.to_string(), vec![("1".to_owned(),"1 мин".to_owned()),("5".to_owned(),"5 мин".to_owned()),("10".to_owned(),"10 мин".to_owned()),("15".to_owned(),"15 мин".to_owned()),("30".to_owned(),"30 мин".to_owned()),("60".to_owned(),"60 мин".to_owned())], |s, v| s.display.screensaver_timeout = v.parse().unwrap_or(10))}
            {choice(state, tr("Вид заставки"), tr("Часы, пустой экран или слайдшоу."), |s| saver_name(s.display.screensaver_style), vec![("clock".to_owned(),tr("Часы")),("blank".to_owned(),tr("Пустой экран")),("slideshow".to_owned(),tr("Слайдшоу"))], |s, v| s.display.screensaver_style = saver_of(&v))}
        </div>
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

        <div class="card">
            {card_heading(tr("Устройства и микшер"))}
            {range(state, tr("Баланс каналов"), tr("50 % — поровну; 0 % — левый канал, 100 % — правый."), |s| s.sound.balance, 0, 100, 5, "%", |s, v| s.sound.balance = v)}
            {flag(state, tr("Моно-звук"), tr("Объединять левый и правый каналы."), |s| s.sound.mono, |s, v| s.sound.mono = v)}
            {text_field(state, tr("Устройство вывода"), tr("Пусто — устройство по умолчанию в системе."), |s| s.sound.output_device.clone(), "По умолчанию", |s, v| s.sound.output_device = v)}
            {text_field(state, tr("Устройство ввода"), tr("Пусто — микрофон по умолчанию."), |s| s.sound.input_device.clone(), "По умолчанию", |s, v| s.sound.input_device = v)}
            {range(state, tr("Чувствительность микрофона"), tr("0–100 %."), |s| s.sound.mic_gain, 0, 100, 5, "%", |s, v| s.sound.mic_gain = v)}
            {flag(state, tr("Шумоподавление"), tr("Убирать фоновый шум с микрофона."), |s| s.sound.noise_suppression, |s, v| s.sound.noise_suppression = v)}
            {flag(state, tr("Пространственный звук"), tr("Объёмное звучание, если доступно."), |s| s.sound.spatial_audio, |s, v| s.sound.spatial_audio = v)}
        </div>
        <div class="card">
            {card_heading(tr("Эквалайзер и эффекты"))}
            {choice(
                state,
                tr("Пресет эквалайзера"),
                tr("Готовая кривая звука."),
                |s| eq_name(s.sound.equalizer),
                vec![
                    ("flat".to_owned(), tr("Ровный")),
                    ("bass".to_owned(), tr("Бас")),
                    ("treble".to_owned(), tr("Высокие")),
                    ("vocal".to_owned(), tr("Вокал")),
                    ("rock".to_owned(), tr("Рок")),
                    ("custom".to_owned(), tr("Свой")),
                ],
                |s, v| s.sound.equalizer = eq_of(&v),
            )}
            {range(state, tr("Усиление басов"), tr("0–12 дБ."), |s| s.sound.bass_boost, 0, 12, 1, " дБ", |s, v| s.sound.bass_boost = v)}
            {flag(state, tr("Нормализация громкости"), tr("Выравнивать громкость между приложениями."), |s| s.sound.normalization, |s, v| s.sound.normalization = v)}
            {flag(state, tr("Приглушать при уведомлениях"), tr("Снижать громкость на время уведомления."), |s| s.sound.ducking, |s, v| s.sound.ducking = v)}
        </div>
        <div class="card">
            {card_heading(tr("Звуки системы"))}
            {choice(
                state,
                tr("Звуковая тема"),
                tr("Набор звуков интерфейса."),
                |s| theme_name(s.sound.sound_theme),
                vec![
                    ("ruston".to_owned(), tr("Ruston")),
                    ("minimal".to_owned(), tr("Минимал")),
                    ("silent".to_owned(), tr("Без звуков")),
                ],
                |s, v| s.sound.sound_theme = theme_of(&v),
            )}
            {flag(state, tr("Звук запуска"), tr("Проигрывать приветствие при старте оболочки."), |s| s.sound.startup_sound, |s, v| s.sound.startup_sound = v)}
            {flag(state, tr("Звук завершения"), tr("Проигрывать при выключении."), |s| s.sound.shutdown_sound, |s, v| s.sound.shutdown_sound = v)}
            {flag(state, tr("Медиа-клавиши"), tr("Реагировать на клавиши воспроизведения."), |s| s.sound.media_keys, |s, v| s.sound.media_keys = v)}
            {flag(state, tr("Запоминать громкость"), tr("Восстанавливать громкость при следующем запуске."), |s| s.sound.remember_volume, |s, v| s.sound.remember_volume = v)}
            {flag(state, tr("Автовоспроизведение"), tr("Начинать воспроизведение медиа при открытии."), |s| s.sound.autoplay_media, |s, v| s.sound.autoplay_media = v)}
        </div>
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

        <div class="card">
            {card_heading(tr("Вид и поведение"))}
            {choice(
                state,
                tr("Позиция тостов"),
                tr("Где появляются всплывающие уведомления."),
                |s| match s.notifications.position {
                    ToastPosition::TopLeft => "top-left",
                    ToastPosition::TopCenter => "top-center",
                    ToastPosition::TopRight => "top-right",
                    ToastPosition::BottomLeft => "bottom-left",
                    ToastPosition::BottomCenter => "bottom-center",
                    ToastPosition::BottomRight => "bottom-right",
                }
                .to_owned(),
                vec![
                    ("top-left".to_owned(), tr("Сверху слева")),
                    ("top-center".to_owned(), tr("Сверху по центру")),
                    ("top-right".to_owned(), tr("Сверху справа")),
                    ("bottom-left".to_owned(), tr("Снизу слева")),
                    ("bottom-center".to_owned(), tr("Снизу по центру")),
                    ("bottom-right".to_owned(), tr("Снизу справа")),
                ],
                |s, v| {
                    s.notifications.position = match v.as_str() {
                        "top-left" => ToastPosition::TopLeft,
                        "top-center" => ToastPosition::TopCenter,
                        "top-right" => ToastPosition::TopRight,
                        "bottom-left" => ToastPosition::BottomLeft,
                        "bottom-center" => ToastPosition::BottomCenter,
                        _ => ToastPosition::BottomRight,
                    };
                },
            )}
            {range(state, tr("Прозрачность тостов"), tr("40–100 %."), |s| s.notifications.opacity, 40, 100, 5, "%", |s, v| s.notifications.opacity = v)}
            {choice(
                state,
                tr("Анимация тостов"),
                tr("Появление уведомлений."),
                |s| match s.notifications.animation {
                    ToastAnimation::Slide => "slide",
                    ToastAnimation::Fade => "fade",
                    ToastAnimation::Scale => "scale",
                }
                .to_owned(),
                vec![("slide".to_owned(), tr("Сдвиг")), ("fade".to_owned(), tr("Плавно")), ("scale".to_owned(), tr("Масштаб"))],
                |s, v| {
                    s.notifications.animation = match v.as_str() {
                        "fade" => ToastAnimation::Fade,
                        "scale" => ToastAnimation::Scale,
                        _ => ToastAnimation::Slide,
                    };
                },
            )}
            {flag(state, tr("Показывать текст уведомления"), tr("Скрывать содержимое, если выключено."), |s| s.notifications.show_preview, |s, v| s.notifications.show_preview = v)}
            {flag(state, tr("Группировать уведомления"), tr("Схлопывать одинаковые уведомления."), |s| s.notifications.group, |s, v| s.notifications.group = v)}
            {flag(state, tr("Не беспокоить в полноэкранном режиме"), tr("Автоматически включать DND в полноэкранных приложениях."), |s| s.notifications.fullscreen_dnd, |s, v| s.notifications.fullscreen_dnd = v)}
            {flag(state, tr("Расписание «Не беспокоить»"), tr("Включать DND по времени."), |s| s.notifications.dnd_schedule, |s, v| s.notifications.dnd_schedule = v)}
            {text_field(state, tr("Начало DND"), tr("Время в формате ЧЧ:ММ."), |s| s.notifications.dnd_start.clone(), "22:00", |s, v| s.notifications.dnd_start = v)}
            {text_field(state, tr("Конец DND"), tr("Время в формате ЧЧ:ММ."), |s| s.notifications.dnd_end.clone(), "08:00", |s, v| s.notifications.dnd_end = v)}
            {choice(
                state,
                tr("Отложить на"),
                tr("Длительность повтора напоминания."),
                |s| s.notifications.snooze.to_string(),
                vec![("5".to_owned(),"5 мин".to_owned()),("10".to_owned(),"10 мин".to_owned()),("15".to_owned(),"15 мин".to_owned()),("30".to_owned(),"30 мин".to_owned())],
                |s, v| s.notifications.snooze = v.parse().unwrap_or(10),
            )}
            {flag(state, tr("Повторять до прочтения"), tr("Напоминать о непрочитанных уведомлениях."), |s| s.notifications.repeat, |s, v| s.notifications.repeat = v)}
            {flag(state, tr("Очищать при выходе"), tr("Удалять историю уведомлений при завершении."), |s| s.notifications.clear_on_exit, |s, v| s.notifications.clear_on_exit = v)}
            {choice(
                state,
                tr("Стиль бейджа"),
                tr("Точка или число непрочитанных."),
                |s| badge_name(s.notifications.badge_style),
                vec![("dot".to_owned(), tr("Точка")), ("count".to_owned(), tr("Число"))],
                |s, v| s.notifications.badge_style = if v == "count" { BadgeStyle::Count } else { BadgeStyle::Dot },
            )}
        </div>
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

        <div class="card">
            {card_heading(tr("Дополнительно"))}
            {select_field(
                state,
                tr("Часовой пояс (переопределение)"),
                tr("Если не выбрано — используется город из раздела «Язык и регион»."),
                |s| s.date_time.timezone_override.clone(),
                timezone_options(tr),
                |s, v| s.date_time.timezone_override = v,
            )}
            {flag(state, tr("Номера недель"), tr("Показывать номер недели в календаре."), |s| s.date_time.show_week_numbers, |s, v| s.date_time.show_week_numbers = v)}
            {choice(
                state,
                tr("Первый экран календаря"),
                tr("Что открывать при нажатии на часы."),
                |s| match s.date_time.first_view {
                    CalendarView::Month => "month",
                    CalendarView::Year => "year",
                    CalendarView::Schedule => "schedule",
                }
                .to_owned(),
                vec![("month".to_owned(), tr("Месяц")), ("year".to_owned(), tr("Год")), ("schedule".to_owned(), tr("Повестка"))],
                |s, v| {
                    s.date_time.first_view = match v.as_str() {
                        "year" => CalendarView::Year,
                        "schedule" => CalendarView::Schedule,
                        _ => CalendarView::Month,
                    };
                },
            )}
            {text_field(state, tr("NTP-сервер"), tr("Адрес сервера синхронизации времени."), |s| s.date_time.ntp_server.clone(), "pool.ntp.org", |s, v| s.date_time.ntp_server = v)}
            {flag(state, tr("Праздники"), tr("Отмечать праздники страны в календаре."), |s| s.date_time.show_holidays, |s, v| s.date_time.show_holidays = v)}
            {text_field(state, tr("Свой формат даты"), tr("Например DD.MM.YYYY или YYYY-MM-DD. Пусто — стандартный формат."), |s| s.date_time.date_custom.clone(), "DD.MM.YYYY", |s, v| s.date_time.date_custom = v)}
        </div>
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

        <div class="card">
            {card_heading(tr("Телеметрия и история"))}
            {flag(state, tr("Статистика использования"), tr("Отправлять анонимную статистику использования."), |s| s.privacy.telemetry_usage, |s, v| s.privacy.telemetry_usage = v)}
            {flag(state, tr("Отчёты о сбоях"), tr("Отправлять отчёты при ошибках."), |s| s.privacy.telemetry_crash, |s, v| s.privacy.telemetry_crash = v)}
            {flag(state, tr("Персональные рекомендации"), tr("Подсказки на основе ваших действий."), |s| s.privacy.personalized, |s, v| s.privacy.personalized = v)}
            {flag(state, tr("История поиска"), tr("Сохранять поисковые запросы."), |s| s.privacy.search_history, |s, v| s.privacy.search_history = v)}
            {flag(state, tr("Недавние документы"), tr("Помнить открытые документы."), |s| s.privacy.recent_documents, |s, v| s.privacy.recent_documents = v)}
            {flag(state, tr("Недавние приложения"), tr("Помнить запущенные приложения."), |s| s.privacy.recent_apps, |s, v| s.privacy.recent_apps = v)}
            {flag(state, tr("Горячая клавиша приватного режима"), tr("Разрешить сочетание для приватного режима."), |s| s.privacy.private_hotkey, |s, v| s.privacy.private_hotkey = v)}
        </div>
        <div class="card">
            {card_heading(tr("Буфер обмена и права"))}
            {choice(
                state,
                tr("Автоочистка буфера"),
                tr("Через сколько секунд очищать системный буфер."),
                |s| s.privacy.clipboard_clear_seconds.to_string(),
                vec![("0".to_owned(), tr("Никогда")), ("10".to_owned(), "10 с".to_owned()), ("30".to_owned(), "30 с".to_owned()), ("60".to_owned(), "60 с".to_owned()), ("300".to_owned(), "5 мин".to_owned())],
                |s, v| s.privacy.clipboard_clear_seconds = v.parse().unwrap_or(0),
            )}
            {flag(state, tr("Хранить изображения"), tr("Сохранять картинки в истории буфера."), |s| s.privacy.clipboard_images, |s, v| s.privacy.clipboard_images = v)}
            {choice(
                state,
                tr("Максимальный размер записи"),
                tr("Лимит одного элемента истории буфера."),
                |s| s.privacy.clipboard_max_kb.to_string(),
                vec![("100".to_owned(), "100 КБ".to_owned()), ("500".to_owned(), "500 КБ".to_owned()), ("1000".to_owned(), "1 МБ".to_owned()), ("5000".to_owned(), "5 МБ".to_owned())],
                |s, v| s.privacy.clipboard_max_kb = v.parse().unwrap_or(500),
            )}
            {flag(state, tr("Доступ к камере"), tr("Разрешить приложениям использовать камеру."), |s| s.privacy.camera_access, |s, v| s.privacy.camera_access = v)}
            {flag(state, tr("Доступ к микрофону"), tr("Разрешить приложениям использовать микрофон."), |s| s.privacy.microphone_access, |s, v| s.privacy.microphone_access = v)}
            {flag(state, tr("Доступ к геолокации"), tr("Разрешить приложениям определять местоположение."), |s| s.privacy.location_access, |s, v| s.privacy.location_access = v)}
            {flag(state, tr("Доступ к уведомлениям"), tr("Разрешить приложениям отправлять уведомления."), |s| s.privacy.notifications_access, |s, v| s.privacy.notifications_access = v)}
            {flag(state, tr("Очищать данные браузера при выходе"), tr("Удалять кэш и историю браузера при завершении."), |s| s.privacy.clear_browser_data_on_exit, |s, v| s.privacy.clear_browser_data_on_exit = v)}
        </div>
    }
    .into_any()
}

fn hot_name(a: HotCornerAction) -> String {
    match a {
        HotCornerAction::None => "none",
        HotCornerAction::QuickSettings => "quick",
        HotCornerAction::AppsMenu => "apps",
        HotCornerAction::ShowDesktop => "desktop",
        HotCornerAction::Notifications => "notifications",
        HotCornerAction::Calendar => "calendar",
    }
    .to_owned()
}
fn hot_options(tr: &dyn Fn(&str) -> String) -> Vec<(String, String)> {
    vec![
        ("none".to_owned(), tr("Нет")),
        ("quick".to_owned(), tr("Быстрые настройки")),
        ("apps".to_owned(), tr("Меню приложений")),
        ("desktop".to_owned(), tr("Показать рабочий стол")),
        ("notifications".to_owned(), tr("Уведомления")),
        ("calendar".to_owned(), tr("Календарь")),
    ]
}
fn hot_of(v: &str) -> HotCornerAction {
    match v {
        "quick" => HotCornerAction::QuickSettings,
        "apps" => HotCornerAction::AppsMenu,
        "desktop" => HotCornerAction::ShowDesktop,
        "notifications" => HotCornerAction::Notifications,
        "calendar" => HotCornerAction::Calendar,
        _ => HotCornerAction::None,
    }
}
fn filter_name(f: ColorFilter) -> String {
    match f {
        ColorFilter::None => "none",
        ColorFilter::Grayscale => "grayscale",
        ColorFilter::Protanopia => "protanopia",
        ColorFilter::Deuteranopia => "deuteranopia",
        ColorFilter::Tritanopia => "tritanopia",
        ColorFilter::Invert => "invert",
    }
    .to_owned()
}
fn filter_of(v: &str) -> ColorFilter {
    match v {
        "grayscale" => ColorFilter::Grayscale,
        "protanopia" => ColorFilter::Protanopia,
        "deuteranopia" => ColorFilter::Deuteranopia,
        "tritanopia" => ColorFilter::Tritanopia,
        "invert" => ColorFilter::Invert,
        _ => ColorFilter::None,
    }
}
fn layout_name(l: MonitorLayout) -> String {
    match l {
        MonitorLayout::Extend => "extend",
        MonitorLayout::Duplicate => "duplicate",
        MonitorLayout::SecondOnly => "secondonly",
    }
    .to_owned()
}
fn layout_of(v: &str) -> MonitorLayout {
    match v {
        "duplicate" => MonitorLayout::Duplicate,
        "secondonly" => MonitorLayout::SecondOnly,
        _ => MonitorLayout::Extend,
    }
}
fn saver_name(s: ScreensaverStyle) -> String {
    match s {
        ScreensaverStyle::Clock => "clock",
        ScreensaverStyle::Blank => "blank",
        ScreensaverStyle::Slideshow => "slideshow",
    }
    .to_owned()
}
fn saver_of(v: &str) -> ScreensaverStyle {
    match v {
        "blank" => ScreensaverStyle::Blank,
        "slideshow" => ScreensaverStyle::Slideshow,
        _ => ScreensaverStyle::Clock,
    }
}
fn eq_name(e: EqPreset) -> String {
    match e {
        EqPreset::Flat => "flat",
        EqPreset::Bass => "bass",
        EqPreset::Treble => "treble",
        EqPreset::Vocal => "vocal",
        EqPreset::Rock => "rock",
        EqPreset::Custom => "custom",
    }
    .to_owned()
}
fn eq_of(v: &str) -> EqPreset {
    match v {
        "bass" => EqPreset::Bass,
        "treble" => EqPreset::Treble,
        "vocal" => EqPreset::Vocal,
        "rock" => EqPreset::Rock,
        "custom" => EqPreset::Custom,
        _ => EqPreset::Flat,
    }
}
fn theme_name(t: SoundTheme) -> String {
    match t {
        SoundTheme::Ruston => "ruston",
        SoundTheme::Minimal => "minimal",
        SoundTheme::Silent => "silent",
    }
    .to_owned()
}
fn theme_of(v: &str) -> SoundTheme {
    match v {
        "minimal" => SoundTheme::Minimal,
        "silent" => SoundTheme::Silent,
        _ => SoundTheme::Ruston,
    }
}
fn badge_name(b: BadgeStyle) -> String {
    match b {
        BadgeStyle::Dot => "dot",
        BadgeStyle::Count => "count",
    }
    .to_owned()
}
fn timezone_options(tr: impl Fn(&str) -> String) -> Vec<(String, String)> {
    let mut out = vec![(String::new(), tr("Как в регионе"))];
    for city in ruston_settings_core::regions::CITIES {
        out.push((city.id.to_owned(), city.id.to_owned()));
    }
    out
}
