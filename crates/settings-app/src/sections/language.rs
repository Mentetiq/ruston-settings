//! Раздел «Язык и регион»: язык системы, страна и город (общий список с Clock),
//! живой предпросмотр местного времени и запись часового пояса для Clock.

use std::time::Duration;

use leptos::prelude::*;
use ruston_settings_core::regions::{
    COUNTRIES, LANGUAGES, cities_of, city_by_id, country_name, date_parts, format_long_date,
    format_time, offset_label,
};
use ruston_settings_core::settings::{ClockFormat, UiLang};
use ruston_settings_core::translate_vars;
use serde_json::Value;

use crate::app::AppState;
use crate::bridge;
use crate::ui::{note, page_header, row};

fn parse_lang(code: &str) -> Option<UiLang> {
    serde_json::from_value::<UiLang>(Value::String(code.to_owned())).ok()
}

fn notify_region(state: AppState, zone_id: &str) {
    if zone_id.is_empty() {
        state.notify(state.tr("Часовой пояс: системный"), false);
        return;
    }
    if let Some(city) = city_by_id(zone_id) {
        let country = country_name(city.country, state.lang.get_untracked());
        let offset = offset_label(Some(zone_id), bridge::now_ms(), bridge::system_offset_min());
        let text = state.trv(
            "Регион изменён: {city}, {country} · {offset}",
            &[
                ("city", city.city),
                ("country", country),
                ("offset", &offset),
            ],
        );
        state.notify(text, false);
    }
}

pub fn render(state: AppState) -> AnyView {
    let tr = move |key: &str| state.tr(key);
    let lang = state.lang.get();
    let is_ru = lang == UiLang::Ru;

    let now = RwSignal::new(bridge::now_ms());
    if let Ok(handle) = set_interval_with_handle(
        move || now.set(bridge::now_ms()),
        Duration::from_millis(1000),
    ) {
        let _keep = StoredValue::new(handle);
    }

    // ---- выбор языка ---------------------------------------------------------
    let language_options = LANGUAGES
        .iter()
        .map(|l| (l.code.to_owned(), l.native.to_owned()))
        .collect::<Vec<_>>();

    let pick_language = move |value: String| {
        let Some(next) = parse_lang(&value) else {
            return;
        };
        state.set_language(next);
        let native = ruston_settings_core::regions::language_info(next.code()).native;
        let text = translate_vars(next, "Язык изменён: {lang}", &[("lang", native)]);
        state.notify(text, false);
    };

    // ---- страна --------------------------------------------------------------
    let mut country_options = vec![(String::new(), tr("Системный часовой пояс"))];
    for country in COUNTRIES {
        country_options.push((
            country.code.to_owned(),
            if is_ru { country.ru } else { country.en }.to_owned(),
        ));
    }

    let pick_country = move |code: String| {
        let first_city = cities_of(&code)
            .first()
            .map(|c| c.id.to_owned())
            .unwrap_or_default();
        state.upd(|s| {
            s.region.country = code;
            s.region.city = first_city.clone();
        });
        let zone = state.get(|s| s.region.city.clone());
        bridge::write_clock_zone((!zone.is_empty()).then_some(zone.as_str()));
        notify_region(state, &zone);
    };

    let pick_city = move |zone_id: String| {
        state.upd(|s| s.region.city = zone_id.clone());
        bridge::write_clock_zone((!zone_id.is_empty()).then_some(zone_id.as_str()));
        notify_region(state, &zone_id);
    };

    let city_select = move || {
        let country = state.settings.with(|s| s.region.country.clone());
        let city = state.settings.with(|s| s.region.city.clone());
        if country.is_empty() {
            return view! {
                <select class="select" aria-label=state.tr("Город") disabled=true>
                    <option value="">{state.tr("Сначала выберите страну")}</option>
                </select>
            }
            .into_any();
        }
        let options = cities_of(&country)
            .into_iter()
            .map(|c| view! { <option value=c.id.to_owned()>{c.city.to_owned()}</option> })
            .collect_view();
        view! {
            <select
                class="select"
                aria-label=state.tr("Город")
                prop:value=city
                on:change=move |event| pick_city(event_target_value(&event))
            >
                {options}
            </select>
        }
        .into_any()
    };

    // ---- предпросмотр времени ------------------------------------------------
    let preview = move || {
        let at = now.get();
        let (zone, seconds, format, lang_now) = state.settings.with(|s| {
            (
                if s.region.city.is_empty() {
                    None
                } else {
                    Some(s.region.city.clone())
                },
                s.date_time.seconds,
                s.date_time.format,
                s.language,
            )
        });
        let sys_offset = bridge::system_offset_min();
        let parts = date_parts(zone.as_deref(), at, sys_offset);
        let time = format_time(&parts, format == ClockFormat::H12, seconds);
        let date = format_long_date(&parts, lang_now);
        let offset = offset_label(zone.as_deref(), at, sys_offset);
        let title = zone
            .as_deref()
            .and_then(city_by_id)
            .map(|c| format!("{}, {}", c.city, country_name(c.country, lang_now)))
            .unwrap_or_else(|| state.tr("Системный часовой пояс"));
        let native = ruston_settings_core::regions::language_info(lang_now.code()).native;
        (title, time, date, offset, native)
    };

    let language_note = (lang != UiLang::Ru && lang != UiLang::En).then(|| {
        note(
            "globe",
            None,
            tr("Интерфейс настроек переведён на русский и английский; остальные языки RustonOS применяются к оболочке, Clock и форматам дат."),
        )
    });

    view! {
        {page_header(
            tr("Язык и регион"),
            tr("Язык системы, страна и город — их использует Clock и форматирование дат."),
        )}
        <div class="card">
            {row(
                tr("Язык системы"),
                tr("Язык интерфейса RustonOS, подсказок и приложения Clock."),
                crate::ui::select(
                    move || state.get(|s| s.language.code()).to_owned(),
                    language_options,
                    || false,
                    tr("Язык системы"),
                    pick_language,
                ),
            )}
            {row(
                tr("Страна"),
                tr("Определяет список городов и часовой пояс."),
                crate::ui::select(
                    move || state.get(|s| s.region.country.clone()),
                    country_options,
                    || false,
                    tr("Страна"),
                    pick_country,
                ),
            )}
            {row(
                tr("Город"),
                tr("Часовой пояс и местное время для будильников Clock."),
                view! { {move || city_select()} }.into_any(),
            )}
        </div>

        <div class="card clockCard regionCard">
            <div class="regionCity">{move || preview().0}</div>
            <div class="clockTime">{move || preview().1}</div>
            <div class="clockDate">{move || preview().2}</div>
            <div class="clockNumeric">
                {move || {
                    let (_, _, _, offset, native) = preview();
                    format!("{offset} · {native}")
                }}
            </div>
        </div>

        {note(
            "globe",
            Some(tr("Связь с Clock.")),
            tr("Страна, город и язык сохраняются в общий профиль: Clock сразу переключает часовой пояс, язык и формат времени, а будильники срабатывают по местному времени."),
        )}
        {language_note}
    }
    .into_any()
}
