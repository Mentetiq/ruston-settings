//! Разделы «Обновления», «Дополнительно / для разработчиков» и расширенные
//! настройки резервного копирования.

use leptos::prelude::*;
use ruston_settings_core::settings::{LogLevel, UpdateChannel};

use crate::app::AppState;
use crate::fields::{choice, flag};
use crate::ui::{card_heading, note, page_header};

fn channel_name(c: UpdateChannel) -> String {
    match c {
        UpdateChannel::Stable => "stable",
        UpdateChannel::Beta => "beta",
    }
    .to_owned()
}

fn log_name(l: LogLevel) -> String {
    match l {
        LogLevel::Error => "error",
        LogLevel::Warn => "warn",
        LogLevel::Info => "info",
        LogLevel::Debug => "debug",
    }
    .to_owned()
}

pub fn updates(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    view! {
        {page_header(
            tr("Обновления"),
            tr("Канал обновлений, расписание проверки и экспериментальные функции."),
        )}
        <div class="card">
            {card_heading(tr("Канал и проверка"))}
            {choice(
                state,
                tr("Канал обновлений"),
                tr("Stable — проверенные сборки, Beta — новые функции раньше."),
                |s| channel_name(s.updates.channel),
                vec![
                    ("stable".to_owned(), tr("Стабильный")),
                    ("beta".to_owned(), tr("Бета")),
                ],
                |s, v| s.updates.channel = if v == "beta" { UpdateChannel::Beta } else { UpdateChannel::Stable },
            )}
            {flag(state, tr("Автопроверка"), tr("Периодически проверять наличие обновлений."), |s| s.updates.auto_check, |s, v| s.updates.auto_check = v)}
            {flag(state, tr("Автозагрузка"), tr("Скачивать обновления автоматически."), |s| s.updates.auto_download, |s, v| s.updates.auto_download = v)}
            {flag(state, tr("Установить при перезапуске"), tr("Применять скачанное обновление при следующем запуске."), |s| s.updates.install_on_restart, |s, v| s.updates.install_on_restart = v)}
            {choice(
                state,
                tr("Интервал проверки"),
                tr("Как часто проверять обновления."),
                |s| s.updates.check_interval_days.to_string(),
                vec![
                    ("1".to_owned(), tr("Каждый день")),
                    ("7".to_owned(), tr("Раз в неделю")),
                    ("14".to_owned(), tr("Раз в 2 недели")),
                    ("30".to_owned(), tr("Раз в месяц")),
                ],
                |s, v| s.updates.check_interval_days = v.parse().unwrap_or(7),
            )}
        </div>
        <div class="card">
            {card_heading(tr("Безопасность обновлений"))}
            {flag(state, tr("Бэкап перед обновлением"), tr("Сохранять резервную копию настроек перед установкой."), |s| s.updates.auto_backup, |s, v| s.updates.auto_backup = v)}
            {flag(state, tr("Бета-функции"), tr("Включить экспериментальные возможности в бета-канале."), |s| s.updates.beta_features, |s, v| s.updates.beta_features = v)}
        </div>
        {note("download", Some(tr("Версия 0.1.0.")), tr("Проверка обновлений выполняется приложением вне оболочки; значения канала и расписания сохраняются в профиле."))}
    }
    .into_any()
}

pub fn advanced(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    view! {
        {page_header(
            tr("Дополнительно"),
            tr("Для разработчиков и отладки: FPS, сетка раскладки, логи, симуляция состояния и эксперименты."),
        )}
        <div class="card">
            {card_heading(tr("Отладка и эксперименты"))}
            {flag(state, tr("Экспериментальные функции"), tr("Включить новые, ещё нестабильные возможности."), |s| s.advanced.experimental, |s, v| s.advanced.experimental = v)}
            {flag(state, tr("Экспериментальные виджеты"), tr("Разрешить новые виджеты рабочего стола."), |s| s.advanced.experimental_widgets, |s, v| s.advanced.experimental_widgets = v)}
            {flag(state, tr("Счётчик FPS"), tr("Показывать частоту кадров оболочки в углу экрана."), |s| s.advanced.fps_overlay, |s, v| s.advanced.fps_overlay = v)}
            {flag(state, tr("Сетка раскладки"), tr("Показывать границы всех элементов интерфейса."), |s| s.advanced.layout_debug, |s, v| s.advanced.layout_debug = v)}
            {flag(state, tr("Медленные анимации"), tr("Замедлить переходы для отладки."), |s| s.advanced.slow_animations, |s, v| s.advanced.slow_animations = v)}
            {choice(
                state,
                tr("Уровень логов"),
                tr("Подробность диагностических сообщений."),
                |s| log_name(s.advanced.log_level),
                vec![
                    ("error".to_owned(), "Error".to_owned()),
                    ("warn".to_owned(), "Warn".to_owned()),
                    ("info".to_owned(), "Info".to_owned()),
                    ("debug".to_owned(), "Debug".to_owned()),
                ],
                |s, v| {
                    s.advanced.log_level = match v.as_str() {
                        "error" => LogLevel::Error,
                        "info" => LogLevel::Info,
                        "debug" => LogLevel::Debug,
                        _ => LogLevel::Warn,
                    };
                },
            )}
        </div>
        <div class="card">
            {card_heading(tr("Симуляция и производительность"))}
            {flag(state, tr("Симулировать «нет сети»"), tr("Показать перечёркнутый значок сети в трее."), |s| s.advanced.simulate_offline, |s, v| s.advanced.simulate_offline = v)}
            {flag(state, tr("Симулировать низкий заряд"), tr("Показать значок разряженной батареи."), |s| s.advanced.simulate_low_battery, |s, v| s.advanced.simulate_low_battery = v)}
            {flag(state, tr("Аппаратное ускорение"), tr("Использовать GPU для анимаций и размытия."), |s| s.advanced.hardware_acceleration, |s, v| s.advanced.hardware_acceleration = v)}
            {flag(state, tr("Отключать размытие при экономии"), tr("Убирать blur при низком заряде и в экономном режиме."), |s| s.advanced.disable_blur_low_power, |s, v| s.advanced.disable_blur_low_power = v)}
        </div>
        {note("code", Some(tr("Параметры для разработчиков.")), tr("FPS, сетка раскладки, медленные анимации и симуляция применяются к оболочке сразу; остальное сохраняется для диагностики."))}
    }
    .into_any()
}

pub fn backup_settings(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    view! {
        <div class="card" id="backup-settings">
            {card_heading(tr("Автоматический бэкап"))}
            {flag(state, tr("Автобэкап"), tr("Периодически сохранять резервную копию настроек."), |s| s.backup.auto_backup, |s, v| s.backup.auto_backup = v)}
            {choice(
                state,
                tr("Интервал"),
                tr("Как часто делать автоматическую копию."),
                |s| s.backup.interval_days.to_string(),
                vec![
                    ("1".to_owned(), tr("Каждый день")),
                    ("7".to_owned(), tr("Раз в неделю")),
                    ("30".to_owned(), tr("Раз в месяц")),
                ],
                |s, v| s.backup.interval_days = v.parse().unwrap_or(7),
            )}
            {choice(
                state,
                tr("Хранить копий"),
                tr("Сколько последних копий оставлять."),
                |s| s.backup.keep_copies.to_string(),
                vec![
                    ("1".to_owned(), "1".to_owned()),
                    ("3".to_owned(), "3".to_owned()),
                    ("5".to_owned(), "5".to_owned()),
                    ("10".to_owned(), "10".to_owned()),
                ],
                |s, v| s.backup.keep_copies = v.parse().unwrap_or(3),
            )}
            {flag(state, tr("Включать обои"), tr("Добавлять свои обои в копию."), |s| s.backup.include_wallpapers, |s, v| s.backup.include_wallpapers = v)}
            {flag(state, tr("Включать шрифты"), tr("Добавлять загруженные шрифты в копию."), |s| s.backup.include_fonts, |s, v| s.backup.include_fonts = v)}
            {flag(state, tr("Включать иконки"), tr("Добавлять пользовательские иконки в копию."), |s| s.backup.include_icons, |s, v| s.backup.include_icons = v)}
            {flag(state, tr("Шифровать копию"), tr("Защищать файл резервной копии паролем."), |s| s.backup.encrypt, |s, v| s.backup.encrypt = v)}
        </div>
    }
    .into_any()
}
