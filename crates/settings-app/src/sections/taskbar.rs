//! Раздел «Панель задач»: пресеты, положение (верх/низ/лево/право), толщина,
//! иконка «Пуск», стекло и граница, состав панели, трей, отдельное размещение
//! приложений (док на любой стороне или на самой панели) и часы в любой точке
//! экрана (в трее, по краям, в центре или свободно с перетаскиванием).

use leptos::prelude::*;
use ruston_settings_core::settings::{
    AppIndicator, AppsPlacement, ClockAnchor, DockAlign, StartIcon, TaskbarPosition, TaskbarPreset,
    TaskbarSettings,
};

use crate::app::AppState;
use crate::fields::{choice, flag, range};
use crate::ui::{
    card_heading, note, page_header, row, row_stack, segmented, segmented_dis, slider, toggle,
    toggle_dis,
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

fn apps_placement_name(p: AppsPlacement) -> &'static str {
    match p {
        AppsPlacement::Dock => "dock",
        AppsPlacement::Taskbar => "taskbar",
        AppsPlacement::Hidden => "hidden",
    }
}

fn dock_align_name(a: DockAlign) -> &'static str {
    match a {
        DockAlign::Start => "start",
        DockAlign::Center => "center",
        DockAlign::End => "end",
    }
}

fn clock_anchor_name(a: ClockAnchor) -> &'static str {
    match a {
        ClockAnchor::Taskbar => "taskbar",
        ClockAnchor::TopLeft => "top-left",
        ClockAnchor::TopCenter => "top-center",
        ClockAnchor::TopRight => "top-right",
        ClockAnchor::MiddleLeft => "middle-left",
        ClockAnchor::Center => "center",
        ClockAnchor::MiddleRight => "middle-right",
        ClockAnchor::BottomLeft => "bottom-left",
        ClockAnchor::BottomCenter => "bottom-center",
        ClockAnchor::BottomRight => "bottom-right",
        ClockAnchor::Free => "free",
    }
}

fn position_options(tr: impl Fn(&str) -> String) -> Vec<(String, String)> {
    vec![
        ("top".to_owned(), tr("Сверху")),
        ("bottom".to_owned(), tr("Снизу")),
        ("left".to_owned(), tr("Слева")),
        ("right".to_owned(), tr("Справа")),
    ]
}

fn parse_position(value: &str) -> TaskbarPosition {
    match value {
        "bottom" => TaskbarPosition::Bottom,
        "left" => TaskbarPosition::Left,
        "right" => TaskbarPosition::Right,
        _ => TaskbarPosition::Top,
    }
}

pub fn render(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);

    let preset_cards = [
        (
            TaskbarPreset::Ruston,
            tr("Ruston"),
            tr("Сверху, краб-«Пуск», док снизу, часы и дата в трее."),
        ),
        (
            TaskbarPreset::Windows,
            tr("Windows"),
            tr("Снизу, приложения на панели, всё в трее как в Windows."),
        ),
        (
            TaskbarPreset::Compact,
            tr("Компактная"),
            tr("Тонкая, сверху, только часы и минимум значков."),
        ),
        (
            TaskbarPreset::Dock,
            tr("Боковая"),
            tr("Панель слева, приложения справа вертикальным доком."),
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
        let dock_cls = format!(
            "tbpDock dock-{} align-{}",
            position_name(tb.dock_position),
            dock_align_name(tb.dock_align)
        );
        let apps_dots = || {
            (0..4)
                .map(|_| view! { <i class="tbpDot"></i> })
                .collect_view()
        };
        let clock_anchor = clock_anchor_name(tb.clock_anchor);
        let clock_style = if tb.clock_anchor == ClockAnchor::Free {
            format!("left:{}%;top:{}%;", tb.clock_x, tb.clock_y)
        } else {
            String::new()
        };
        view! {
            <div class=format!("tbp tb-{position}")>
                <div class="tbpBar">
                    {tb.show_start.then(|| view! { <span class="tbpStart"></span> })}
                    {(tb.apps_placement == AppsPlacement::Taskbar && !vertical)
                        .then(|| view! { <span class="tbpApps">{apps_dots()}</span> })}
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
                                {(tb.show_clock && tb.clock_anchor == ClockAnchor::Taskbar)
                                    .then(|| view! { <span class="tbpClock"></span> })}
                            </span>
                        }
                    })}
                </div>
                {(tb.apps_placement == AppsPlacement::Dock).then(|| {
                    view! { <div class=dock_cls.clone()>{apps_dots()}</div> }
                })}
                {(tb.show_clock && tb.clock_anchor != ClockAnchor::Taskbar).then(|| {
                    view! {
                        <div class=format!("tbpClockW anchor-{clock_anchor}") style=clock_style.clone()>
                            {tb.show_date.then(|| view! { <i></i> })}
                            <b></b>
                        </div>
                    }
                })}
            </div>
        }
    };

    let anchors = [
        (ClockAnchor::Taskbar, tr("В трее")),
        (ClockAnchor::TopLeft, tr("Сверху слева")),
        (ClockAnchor::TopCenter, tr("Сверху в центре")),
        (ClockAnchor::TopRight, tr("Сверху справа")),
        (ClockAnchor::MiddleLeft, tr("Слева по центру")),
        (ClockAnchor::Center, tr("В центре")),
        (ClockAnchor::MiddleRight, tr("Справа по центру")),
        (ClockAnchor::BottomLeft, tr("Снизу слева")),
        (ClockAnchor::BottomCenter, tr("Снизу в центре")),
        (ClockAnchor::BottomRight, tr("Снизу справа")),
        (ClockAnchor::Free, tr("Свободно")),
    ];
    let anchor_buttons = anchors
        .into_iter()
        .map(|(anchor, label)| {
            view! {
                <button
                    type="button"
                    class=move || {
                        if state.get(|s| s.taskbar.clock_anchor) == anchor {
                            "anchorBtn on"
                        } else {
                            "anchorBtn"
                        }
                    }
                    on:click=move |_| state.upd(|s| {
                        s.taskbar.clock_anchor = anchor;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    })
                >
                    {label}
                </button>
            }
        })
        .collect_view();

    view! {
        {page_header(
            tr("Панель задач"),
            tr("Полностью гибкая раскладка: панель, приложения, трей и часы в любом месте экрана."),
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
                    position_options(tr),
                    move |value| {
                        let position = parse_position(&value);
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
            {card_heading(tr("Содержимое панели задач и трей"))}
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
        </div>
        <div class="card">
            {card_heading(tr("Приложения"))}
            {row_stack(
                tr("Где показывать приложения"),
                tr("Отдельный док, прямо на панели задач или скрыть значки приложений (они останутся в меню «Пуск»)."),
                segmented(
                    move || apps_placement_name(state.get(|s| s.taskbar.apps_placement)).to_owned(),
                    vec![
                        ("dock".to_owned(), tr("Док")),
                        ("taskbar".to_owned(), tr("На панели")),
                        ("hidden".to_owned(), tr("Скрыть")),
                    ],
                    move |value| {
                        let placement = match value.as_str() {
                            "taskbar" => AppsPlacement::Taskbar,
                            "hidden" => AppsPlacement::Hidden,
                            _ => AppsPlacement::Dock,
                        };
                        state.upd(|s| {
                            s.taskbar.apps_placement = placement;
                            s.taskbar.preset = TaskbarPreset::Custom;
                        });
                    },
                ),
            )}
            {row(
                tr("Сторона дока"),
                tr("Где стоит отдельный док с приложениями: верх, низ, слева или справа. Можно поставить с другой стороны от панели задач."),
                segmented_dis(
                    move || position_name(state.get(|s| s.taskbar.dock_position)).to_owned(),
                    position_options(tr),
                    move || state.get(|s| s.taskbar.apps_placement) != AppsPlacement::Dock,
                    move |value| {
                        let position = parse_position(&value);
                        state.upd(|s| {
                            s.taskbar.dock_position = position;
                            s.taskbar.preset = TaskbarPreset::Custom;
                        });
                    },
                ),
            )}
            {row(
                tr("Выравнивание дока"),
                tr("По краю, по центру или по другому краю рабочей стороны."),
                segmented_dis(
                    move || dock_align_name(state.get(|s| s.taskbar.dock_align)).to_owned(),
                    vec![
                        ("start".to_owned(), tr("По краю")),
                        ("center".to_owned(), tr("По центру")),
                        ("end".to_owned(), tr("По другому краю")),
                    ],
                    move || state.get(|s| s.taskbar.apps_placement) != AppsPlacement::Dock,
                    move |value| {
                        let align = match value.as_str() {
                            "start" => DockAlign::Start,
                            "end" => DockAlign::End,
                            _ => DockAlign::Center,
                        };
                        state.upd(|s| {
                            s.taskbar.dock_align = align;
                            s.taskbar.preset = TaskbarPreset::Custom;
                        });
                    },
                ),
            )}
            {note(
                "layout-grid",
                Some(tr("Любая комбинация.")),
                tr("Например: панель задач сверху, приложения слева или справа, часы в центре экрана — всё задаётся независимо."),
            )}
        </div>
        <div class="card">
            {card_heading(tr("Часы"))}
            {row(
                tr("Часы"),
                tr("Показывать часы в трее или отдельным виджетом на рабочем столе."),
                toggle(
                    move || state.get(|s| s.taskbar.show_clock),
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
                    move || !state.get(|s| s.taskbar.show_clock),
                    move |v| state.upd(|s| {
                        s.taskbar.show_date = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {row(
                tr("Секунды"),
                tr("Показывать секунды в часах."),
                toggle_dis(
                    move || state.get(|s| s.taskbar.seconds),
                    move || !state.get(|s| s.taskbar.show_clock),
                    move |v| state.upd(|s| {
                        s.taskbar.seconds = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            <div class="block">
                <div class="blockTitle">{tr("Где показывать часы")}</div>
                <div class="anchorGrid">{anchor_buttons}</div>
            </div>
            {move || {
                (state.get(|s| s.taskbar.clock_anchor) == ClockAnchor::Free).then(|| {
                    view! {
                        {row_stack(
                            tr("Свободное положение по горизонтали"),
                            tr("0% — левый край, 100% — правый. На рабочем столе часы можно перетаскивать мышью."),
                            view! {
                                <div class="sliderWithValue">
                                    {slider(
                                        move || state.get(|s| s.taskbar.clock_x),
                                        0,
                                        100,
                                        1,
                                        tr("Свободное положение по горизонтали"),
                                        move |v| state.upd(|s| {
                                            s.taskbar.clock_x = v.clamp(0, 100);
                                            s.taskbar.preset = TaskbarPreset::Custom;
                                        }),
                                    )}
                                    <span>{move || format!("{}%", state.get(|s| s.taskbar.clock_x))}</span>
                                </div>
                            }
                            .into_any(),
                        )}
                        {row_stack(
                            tr("Свободное положение по вертикали"),
                            tr("0% — верх, 100% — низ."),
                            view! {
                                <div class="sliderWithValue">
                                    {slider(
                                        move || state.get(|s| s.taskbar.clock_y),
                                        0,
                                        100,
                                        1,
                                        tr("Свободное положение по вертикали"),
                                        move |v| state.upd(|s| {
                                            s.taskbar.clock_y = v.clamp(0, 100);
                                            s.taskbar.preset = TaskbarPreset::Custom;
                                        }),
                                    )}
                                    <span>{move || format!("{}%", state.get(|s| s.taskbar.clock_y))}</span>
                                </div>
                            }
                            .into_any(),
                        )}
                    }
                })
            }}
            {row_stack(
                tr("Размер часов"),
                tr("Кегль часов на панели задач или на рабочем столе, 12–48 px."),
                view! {
                    <div class="sliderWithValue">
                        {slider(
                            move || state.get(|s| s.taskbar.clock_size),
                            12,
                            48,
                            1,
                            tr("Размер часов"),
                            move |v| state.upd(|s| {
                                s.taskbar.clock_size = v.clamp(12, 48);
                                s.taskbar.preset = TaskbarPreset::Custom;
                            }),
                        )}
                        <span>{move || format!("{} px", state.get(|s| s.taskbar.clock_size))}</span>
                    </div>
                }
                .into_any(),
            )}
            {row(
                tr("Плашка под часами"),
                tr("Стеклянная подложка вокруг часов на рабочем столе. В трее не используется."),
                toggle(
                    move || state.get(|s| s.taskbar.clock_card),
                    move |v| state.upd(|s| {
                        s.taskbar.clock_card = v;
                        s.taskbar.preset = TaskbarPreset::Custom;
                    }),
                ),
            )}
            {note(
                "clock",
                Some(tr("Часы где угодно.")),
                tr("Выберите «В трее» или любое место на экране: сверху, справа, в центре, в углу. Режим «Свободно» позволяет перетаскивать часы мышью по рабочему столу."),
            )}
        </div>
        <div class="card">
            {card_heading(tr("Тонкая настройка панели"))}
            {flag(state, tr("Автоскрытие панели"), tr("Панель прячется к краю и появляется при наведении."), |s| s.taskbar.auto_hide, |s, v| { s.taskbar.auto_hide = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {flag(state, tr("Плавающая панель"), tr("Отступ от края экрана и собственное скругление."), |s| s.taskbar.floating, |s, v| { s.taskbar.floating = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {range(state, tr("Отступ от края"), tr("Для плавающей панели, 0–24 px."), |s| s.taskbar.margin, 0, 24, 1, " px", |s, v| { s.taskbar.margin = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {range(state, tr("Скругление панели"), tr("Радиус углов, 0–28 px."), |s| s.taskbar.radius, 0, 28, 1, " px", |s, v| { s.taskbar.radius = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {range(state, tr("Плотность фона панели"), tr("20–100 %."), |s| s.taskbar.opacity, 20, 100, 5, "%", |s, v| { s.taskbar.opacity = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {range(state, tr("Насыщенность панели"), tr("50–150 %."), |s| s.taskbar.saturation, 50, 150, 5, "%", |s, v| { s.taskbar.saturation = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {range(state, tr("Размер иконок приложений"), tr("Для приложений на панели задач, 14–36 px."), |s| s.taskbar.app_icon_size, 14, 36, 1, " px", |s, v| { s.taskbar.app_icon_size = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {flag(state, tr("Подпись у «Пуск»"), tr("Показывать «RustonOS» рядом с иконкой «Пуск»."), |s| s.taskbar.start_label, |s, v| { s.taskbar.start_label = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {range(state, tr("Размер иконок трея"), tr("12–26 px."), |s| s.taskbar.tray_icon_size, 12, 26, 1, " px", |s, v| { s.taskbar.tray_icon_size = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {flag(state, tr("Скрытые иконки трея"), tr("Убирать часть значков трея под стрелку."), |s| s.taskbar.tray_hidden_icons, |s, v| { s.taskbar.tray_hidden_icons = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {choice(
                state,
                tr("Индикатор запущенных приложений"),
                tr("Точка, линия, свечение или без индикатора."),
                |s| match s.taskbar.app_indicator {
                    AppIndicator::Dot => "dot",
                    AppIndicator::Line => "line",
                    AppIndicator::Glow => "glow",
                    AppIndicator::Off => "off",
                }
                .to_owned(),
                vec![
                    ("dot".to_owned(), tr("Точка")),
                    ("line".to_owned(), tr("Линия")),
                    ("glow".to_owned(), tr("Свечение")),
                    ("off".to_owned(), tr("Скрыть")),
                ],
                |s, v| {
                    s.taskbar.app_indicator = match v.as_str() {
                        "line" => AppIndicator::Line,
                        "glow" => AppIndicator::Glow,
                        "off" => AppIndicator::Off,
                        _ => AppIndicator::Dot,
                    };
                    s.taskbar.preset = TaskbarPreset::Custom;
                },
            )}
        </div>
        <div class="card">
            {card_heading(tr("Внешний вид дока"))}
            {flag(state, tr("Увеличение при наведении"), tr("Иконки дока приподнимаются и увеличиваются."), |s| s.taskbar.dock_magnify, |s, v| { s.taskbar.dock_magnify = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {range(state, tr("Сила увеличения"), tr("Масштаб иконки при наведении, 100–150 %."), |s| s.taskbar.dock_hover_scale, 100, 150, 2, "%", |s, v| { s.taskbar.dock_hover_scale = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {range(state, tr("Промежуток между иконками"), tr("4–24 px."), |s| s.taskbar.dock_gap, 4, 24, 1, " px", |s, v| { s.taskbar.dock_gap = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {range(state, tr("Скругление дока"), tr("0–36 px."), |s| s.taskbar.dock_radius, 0, 36, 1, " px", |s, v| { s.taskbar.dock_radius = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {range(state, tr("Плотность фона дока"), tr("20–100 %."), |s| s.taskbar.dock_opacity, 20, 100, 5, "%", |s, v| { s.taskbar.dock_opacity = v; s.taskbar.preset = TaskbarPreset::Custom; })}
        </div>
        <div class="card">
            {card_heading(tr("Апплеты панели задач"))}
            {flag(state, tr("Переключатель рабочих столов"), tr("Кнопки 1–3 для быстрого переключения столов на панели."), |s| s.taskbar.show_workspace_switch, |s, v| { s.taskbar.show_workspace_switch = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {flag(state, tr("Список окон"), tr("Кнопки открытых окон прямо на панели задач."), |s| s.taskbar.show_task_list, |s, v| { s.taskbar.show_task_list = v; s.taskbar.preset = TaskbarPreset::Custom; })}
            {flag(state, tr("Кнопка «Свернуть всё»"), tr("Показать рабочий стол одним нажатием."), |s| s.taskbar.show_desktop_button, |s, v| { s.taskbar.show_desktop_button = v; s.taskbar.preset = TaskbarPreset::Custom; })}
        </div>
        {note(
            "panel-bottom",
            Some(tr("Применяется сразу.")),
            tr("Изменения панели задач, приложений, трея и часов сразу передаются оболочке RustonOS и сохраняются в профиль. Любая ручная правка переводит раскладку в режим «Свои настройки»."),
        )}
    }
    .into_any()
}
