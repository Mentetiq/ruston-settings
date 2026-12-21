//! Раздел «Питание и батарея».

use leptos::prelude::*;
use ruston_settings_core::settings::{LidAction, PowerButtonAction, PowerMode};

use crate::app::AppState;
use crate::fields::{choice, flag, range};
use crate::ui::{card_heading, note, page_header};

fn mode_name(m: PowerMode) -> String {
    match m {
        PowerMode::Saver => "saver",
        PowerMode::Balanced => "balanced",
        PowerMode::Performance => "performance",
    }
    .to_owned()
}

fn lid_name(a: LidAction) -> String {
    match a {
        LidAction::Sleep => "sleep",
        LidAction::Hibernate => "hibernate",
        LidAction::ShutDown => "shutdown",
        LidAction::DoNothing => "donothing",
    }
    .to_owned()
}

fn button_name(a: PowerButtonAction) -> String {
    match a {
        PowerButtonAction::Ask => "ask",
        PowerButtonAction::Sleep => "sleep",
        PowerButtonAction::ShutDown => "shutdown",
        PowerButtonAction::Restart => "restart",
    }
    .to_owned()
}

pub fn render(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    view! {
        {page_header(
            tr("Питание и батарея"),
            tr("Режимы энергии, таймауты сна, действие крышки и зарядка."),
        )}
        <div class="card">
            {card_heading(tr("Режим работы"))}
            {choice(
                state,
                tr("Режим питания"),
                tr("Экономный снижает нагрузку, производительный — максимальная отзывчивость."),
                |s| mode_name(s.power.mode),
                vec![
                    ("saver".to_owned(), tr("Экономный")),
                    ("balanced".to_owned(), tr("Сбалансированный")),
                    ("performance".to_owned(), tr("Производительность")),
                ],
                |s, v| {
                    s.power.mode = match v.as_str() {
                        "saver" => PowerMode::Saver,
                        "performance" => PowerMode::Performance,
                        _ => PowerMode::Balanced,
                    };
                },
            )}
            {range(state, tr("Порог экономии"), tr("При каком заряде включать экономию, 5–50 %."), |s| s.power.saver_threshold, 5, 50, 5, "%", |s, v| s.power.saver_threshold = v)}
            {flag(state, tr("Приглушать экран"), tr("В режиме экономии снижать яркость."), |s| s.power.saver_dim, |s, v| s.power.saver_dim = v)}
            {flag(state, tr("Останавливать живые обои"), tr("В режиме экономии отключать анимацию обоев."), |s| s.power.saver_pause_wallpaper, |s, v| s.power.saver_pause_wallpaper = v)}
            {flag(state, tr("Скрывать виджеты"), tr("В режиме экономии скрывать виджеты рабочего стола."), |s| s.power.saver_pause_widgets, |s, v| s.power.saver_pause_widgets = v)}
        </div>
        <div class="card">
            {card_heading(tr("Таймауты и кнопки"))}
            {choice(
                state,
                tr("Выключение экрана"),
                tr("Через сколько минут бездействия гасить экран."),
                |s| s.power.screen_off_min.to_string(),
                vec![
                    ("1".to_owned(), "1 мин".to_owned()),
                    ("2".to_owned(), "2 мин".to_owned()),
                    ("5".to_owned(), "5 мин".to_owned()),
                    ("10".to_owned(), "10 мин".to_owned()),
                    ("15".to_owned(), "15 мин".to_owned()),
                    ("30".to_owned(), "30 мин".to_owned()),
                ],
                |s, v| s.power.screen_off_min = v.parse().unwrap_or(10),
            )}
            {choice(
                state,
                tr("Сон"),
                tr("Через сколько минут бездействия уходить в сон."),
                |s| s.power.sleep_min.to_string(),
                vec![
                    ("2".to_owned(), "2 мин".to_owned()),
                    ("5".to_owned(), "5 мин".to_owned()),
                    ("10".to_owned(), "10 мин".to_owned()),
                    ("15".to_owned(), "15 мин".to_owned()),
                    ("30".to_owned(), "30 мин".to_owned()),
                    ("60".to_owned(), "60 мин".to_owned()),
                ],
                |s, v| s.power.sleep_min = v.parse().unwrap_or(15),
            )}
            {choice(
                state,
                tr("Гибернация"),
                tr("Через сколько минут бездействия уходить в гибернацию."),
                |s| s.power.hibernate_min.to_string(),
                vec![
                    ("0".to_owned(), tr("Никогда")),
                    ("30".to_owned(), "30 мин".to_owned()),
                    ("60".to_owned(), "60 мин".to_owned()),
                    ("120".to_owned(), "120 мин".to_owned()),
                ],
                |s, v| s.power.hibernate_min = v.parse().unwrap_or(0),
            )}
            {choice(
                state,
                tr("Закрытие крышки"),
                tr("Что делать при закрытии крышки ноутбука."),
                |s| lid_name(s.power.lid_action),
                vec![
                    ("sleep".to_owned(), tr("Сон")),
                    ("hibernate".to_owned(), tr("Гибернация")),
                    ("shutdown".to_owned(), tr("Выключить")),
                    ("donothing".to_owned(), tr("Ничего не делать")),
                ],
                |s, v| {
                    s.power.lid_action = match v.as_str() {
                        "hibernate" => LidAction::Hibernate,
                        "shutdown" => LidAction::ShutDown,
                        "donothing" => LidAction::DoNothing,
                        _ => LidAction::Sleep,
                    };
                },
            )}
            {choice(
                state,
                tr("Кнопка питания"),
                tr("Действие кнопки питания."),
                |s| button_name(s.power.power_button_action),
                vec![
                    ("ask".to_owned(), tr("Спросить")),
                    ("sleep".to_owned(), tr("Сон")),
                    ("shutdown".to_owned(), tr("Выключить")),
                    ("restart".to_owned(), tr("Перезапустить")),
                ],
                |s, v| {
                    s.power.power_button_action = match v.as_str() {
                        "sleep" => PowerButtonAction::Sleep,
                        "shutdown" => PowerButtonAction::ShutDown,
                        "restart" => PowerButtonAction::Restart,
                        _ => PowerButtonAction::Ask,
                    };
                },
            )}
            {flag(state, tr("Отключать USB в режиме сна"), tr("Экономить энергию на USB-портах."), |s| s.power.usb_suspend, |s, v| s.power.usb_suspend = v)}
            {flag(state, tr("Процент батареи"), tr("Показывать заряд в процентах в трее."), |s| s.power.show_battery_percent, |s, v| s.power.show_battery_percent = v)}
            {choice(
                state,
                tr("Лимит зарядки"),
                tr("Максимальный уровень заряда для долгого срока службы батареи."),
                |s| s.power.charge_limit.to_string(),
                vec![
                    ("60".to_owned(), "60 %".to_owned()),
                    ("80".to_owned(), "80 %".to_owned()),
                    ("100".to_owned(), "100 %".to_owned()),
                ],
                |s, v| s.power.charge_limit = v.parse().unwrap_or(100),
            )}
            {flag(state, tr("Уведомлять о низком заряде"), tr("Показывать уведомление при разряде."), |s| s.power.low_battery_notify, |s, v| s.power.low_battery_notify = v)}
        </div>
        {note("power", Some(tr("Настройки сохраняются.")), tr("Реальные таймауты, лимит зарядки и действия кнопок применяются системой там, где есть доступ к управлению питанием; в веб-оболочке значения сохраняются и передаются приложениям."))}
    }
    .into_any()
}
