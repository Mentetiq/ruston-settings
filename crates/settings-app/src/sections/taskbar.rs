//! Раздел «Панель задач»: пресеты, положение (верх/низ/лево/право), толщина,
//! иконка «Пуск», стекло и граница, состав панели и трей (сеть, звук, батарея,
//! быстрые настройки, уведомления, часы, дата, секунды).

use leptos::prelude::*;
use ruston_settings_core::settings::{StartIcon, TaskbarPosition, TaskbarPreset, TaskbarSettings};

use crate::app::AppState;
use crate::ui::{
    card_heading, note, page_header, row, row_stack, segmented, slider, toggle, toggle_dis,
};

fn position_name(p: TaskbarPosition) -> &'static str {
    match p {
        TaskbarPosition::Top => "top",
        TaskbarPosition::Bottom => "bottom",
        TaskbarPosition::Left => "left",
        TaskbarPosition::Right => "right",
    }
}

fn start_icon_name(icon: StartIcon) -> &'static str {
    match icon {
        StartIcon::Crab => "crab",
        StartIcon::Gear => "gear",
        StartIcon::Star => "star",
        StartIcon::Grid => "grid",
    }
}

pub fn render(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);

    let preset_cards = [
        (
            TaskbarPreset::Ruston,
            tr("Ruston"),
            tr("Сверху, краб-«Пуск», часы и дата в трее."),
        ),
        (
            TaskbarPreset::Windows,
            tr("Windows"),
            tr("Снизу, крупнее, всё в трее как в Windows."),
        ),
        (
            TaskbarPreset::Compact,
            tr("Компактная"),
            tr("Тонкая, сверху, только часы и минимум значков."),
        ),
        (
            TaskbarPreset::Dock,
            tr("Боковая"),
            tr("Слева вертикальной полосой, как боковой док."),
        ),
    ]
    .into_iter()
    .map(|(preset, title, hint)| {
        view! {
            <button
                type="button"
                class=move || {
                    if state.get(|s| s.taskbar.preset) == preset {
                        "presetCard on"
                    } else {
                        "presetCard"
                    }
                }
                on:click=move |_| {
                    state.upd(|s| s.taskbar = TaskbarSettings::preset(preset));
                }
            >
                <b>{title}</b>
                <span>{hint}</span>
            </button>
        }
    })
    .collect_view();

    let preview = move || {
        let tb = state.get(|s| s.taskbar.clone());
        let position = position_name(tb.position);
        let vertical = matches!(tb.position, TaskbarPosition::Left | TaskbarPosition::Right);
        view! {
            <div class=format!("tbp tb-{position}")>
                <div class="tbpBar">
                    {tb.show_start.then(|| view! { <span class="tbpStart"></span> })}
                    {(!vertical && tb.show_search)
                        .then(|| view! { <span class="tbpDot"></span> })}
                    <span class="tbpGrow"></span>
                    {tb.show_tray.then(|| {
                        view! {
                            <span class="tbpTray">
                                {tb.show_network.then(|| view! { <i class="tbpDot"></i> })}
                                {tb.show_volume.then(|| view! { <i class="tbpDot"></i> })}
                                {tb.show_battery.then(|| view! { <i class="tbpDot"></i> })}
                                {tb.show_quick.then(|| view! { <i class="tbpDot"></i> })}
                                {tb.show_notifications.then(|| view! { <i class="tbpDot"></i> })}
                                {tb.show_clock.then(|| view! { <span class="tbpClock"></span> })}
                            </span>
                        }
                    })}
                </div>
            </div>
        }
    };

    view! {
        {page_header(
            tr("Панель задач"),
            tr("Вид, положение, иконка «Пуск» и трей панели задач RustonOS."),
        )}
        <div class="card">
            {card_heading(tr("Пресеты"))}
            <div class="presetGrid">{preset_cards}</div>
        </div>
        <div class="card">
            {card_heading(tr("Предпросмотр"))}
            {move || preview()}
            {row(
                tr("Положение панели задач"),
                tr("Верх, низ, левая или правая сторона экрана."),
                segmented(
                    move || position_name(state.get(|s| s.taskbar.position)).to_owned(),
                    vec![
                        ("top".to_owned(), tr("Сверху")),
                        ("bottom".to_owned(), tr("Снизу")),
                        ("left".to_owned(), tr("Слева")),
                        ("right".to_owned(), tr("Справа")),
                    ],
                    move |value| {
                        let position = match value.as_str() {
                            "bottom" => TaskbarPosition::Bottom,
                            "left" => TaskbarPosition::Left,
                            "right" => TaskbarPosition::Right,
                            _ => TaskbarPosition::Top,
                        };
                        state.upd(|s| {
                            s.taskbar.position = position;
                            s.taskbar.preset = TaskbarPreset::Custom;
                        });
                    },
                ),
            )}
            {row_stack(
                tr("Толщина панели"),
                tr("Высота для верхней/нижней и ширина для боковой панели, 32–64 px."),
                view! {
                    <div class="sliderWithValue">
                        {slider(
                            move || state.get(|s| s.taskbar.size),
                            32,
                            64,
                            1,
                            tr("Толщина панели"),
                            move |v| state.upd(|s| {
                                s.taskbar.size = v.clamp(32, 64);
                                s.taskbar.preset = TaskbarPreset::Custom;
                            }),
                        )}
                        <span>{move || format!("{} px", state.get(|s| s.taskbar.size))}</span>
                    </div>
                }
                .into_any(),
            )}
            {row_stack(
                tr("Иконка «Пуск»"),
                tr("Что стоит в углу панели задач вместо кнопки «Пуск»."),
                segmented(
                    move || start_icon_name(state.get(|s| s.taskbar.start_icon)).to_owned(),
                    vec![
                        ("crab".to_owned(), tr("Краб")),
                        ("gear".to_owned(), tr("Шестерёнка")),
                        ("star".to_owned(), tr("Звезда")),
                        ("grid".to_owned(), tr("Сетка")),
                    ],
                    move |value| {
                        let icon = match value.as_str() {
                            "gear" => StartIcon::Gear,
                            "star" => StartIcon::Star,
                            "grid" => StartIcon::Grid,
                            _ => StartIcon::Crab,
                        };
                        state.upd(|s| {
                            s.taskbar.start_icon = icon;
                            s.taskbar.preset = TaskbarPreset::Custom;
                        });
                    },
                ),
            )}
            {row(
                tr("Стеклянный фон"),
                tr("Полупрозрачный размытый фон панели. Выключите для плотной подложки."),
                toggle(
                    move || state.get(|s| s.taskbar.glass),
                    move |v| state.upd(|s| {
                        s.taskbar.glass = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Граница панели"),
                tr("Тонкая линия-разделитель по краю панели задач."),
                toggle(
                    move || state.get(|s| s.taskbar.border),
                    move |v| state.upd(|s| {
                        s.taskbar.border = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
        </div>
        <div class="card">
            {card_heading(tr("Содержимое панели задач"))}
            {row(
                tr("Кнопка «Пуск»"),
                tr("Показывать кнопку «Пуск» в углу панели задач."),
                toggle(
                    move || state.get(|s| s.taskbar.show_start),
                    move |v| state.upd(|s| {
                        s.taskbar.show_start = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Поиск"),
                tr("Значок лупы на панели задач."),
                toggle(
                    move || state.get(|s| s.taskbar.show_search),
                    move |v| state.upd(|s| {
                        s.taskbar.show_search = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Трей на панели задач"),
                tr("Область уведомлений: значки состояния и часы. Если выключить, трей скрывается целиком."),
                toggle(
                    move || state.get(|s| s.taskbar.show_tray),
                    move |v| state.upd(|s| {
                        s.taskbar.show_tray = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Значок сети"),
                tr("Wi-Fi / сеть в трее."),
                toggle_dis(
                    move || state.get(|s| s.taskbar.show_network),
                    move || !state.get(|s| s.taskbar.show_tray),
                    move |v| state.upd(|s| {
                        s.taskbar.show_network = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Значок звука"),
                tr("Громкость в трее."),
                toggle_dis(
                    move || state.get(|s| s.taskbar.show_volume),
                    move || !state.get(|s| s.taskbar.show_tray),
                    move |v| state.upd(|s| {
                        s.taskbar.show_volume = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Батарея"),
                tr("Индикатор заряда в трее."),
                toggle_dis(
                    move || state.get(|s| s.taskbar.show_battery),
                    move || !state.get(|s| s.taskbar.show_tray),
                    move |v| state.upd(|s| {
                        s.taskbar.show_battery = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Быстрые настройки"),
                tr("Кнопка ползунков в трее: громкость, яркость, тема."),
                toggle_dis(
                    move || state.get(|s| s.taskbar.show_quick),
                    move || !state.get(|s| s.taskbar.show_tray),
                    move |v| state.upd(|s| {
                        s.taskbar.show_quick = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Уведомления"),
                tr("Колокольчик с центром уведомлений в трее."),
                toggle_dis(
                    move || state.get(|s| s.taskbar.show_notifications),
                    move || !state.get(|s| s.taskbar.show_tray),
                    move |v| state.upd(|s| {
                        s.taskbar.show_notifications = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Часы"),
                tr("Текущее время в трее."),
                toggle_dis(
                    move || state.get(|s| s.taskbar.show_clock),
                    move || !state.get(|s| s.taskbar.show_tray),
                    move |v| state.upd(|s| {
                        s.taskbar.show_clock = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Дата"),
                tr("День недели, число и месяц рядом с часами."),
                toggle_dis(
                    move || state.get(|s| s.taskbar.show_date),
                    move || {
                        !state.get(|s| s.taskbar.show_tray)
                            || !state.get(|s| s.taskbar.show_clock)
                    },
                    move |v| state.upd(|s| {
                        s.taskbar.show_date = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Секунды"),
                tr("Показывать секунды в часах на панели задач."),
                toggle_dis(
                    move || state.get(|s| s.taskbar.seconds),
                    move || {
                        !state.get(|s| s.taskbar.show_tray)
                            || !state.get(|s| s.taskbar.show_clock)
                    },
                    move |v| state.upd(|s| {
                        s.taskbar.seconds = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
        </div>
        {note(
            "panel-bottom",
            Some(tr("Применяется сразу.")),
            tr("Изменения панели задач и трея сразу передаются оболочке RustonOS и сохраняются в профиль. Любая ручная правка переводит панель в режим «Свои настройки»."),
        )}
    }
    .into_any()
}
