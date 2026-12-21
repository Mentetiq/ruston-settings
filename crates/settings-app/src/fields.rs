//! Компактные конструкторы строк для больших разделов настроек: все
//! обработчики работают с `Settings`, подписка на изменения идёт через
//! `AppState::get` (реактивно).

use leptos::prelude::*;
use ruston_settings_core::Settings;

use crate::app::AppState;
use crate::ui::{row, segmented_dis, slider_dis, toggle_dis};

pub fn flag(
    state: AppState,
    title: String,
    sub: String,
    get: fn(&Settings) -> bool,
    set: fn(&mut Settings, bool),
) -> AnyView {
    flag_dis(state, title, sub, get, |_| false, set)
}

pub fn flag_dis(
    state: AppState,
    title: String,
    sub: String,
    get: fn(&Settings) -> bool,
    dis: fn(&Settings) -> bool,
    set: fn(&mut Settings, bool),
) -> AnyView {
    row(
        title,
        sub,
        toggle_dis(
            move || state.get(get),
            move || state.get(dis),
            move |value| state.upd(|s| set(s, value)),
        ),
    )
}

pub fn choice(
    state: AppState,
    title: String,
    sub: String,
    get: fn(&Settings) -> String,
    options: Vec<(String, String)>,
    set: fn(&mut Settings, String),
) -> AnyView {
    choice_dis(state, title, sub, get, options, |_| false, set)
}

pub fn choice_dis(
    state: AppState,
    title: String,
    sub: String,
    get: fn(&Settings) -> String,
    options: Vec<(String, String)>,
    dis: fn(&Settings) -> bool,
    set: fn(&mut Settings, String),
) -> AnyView {
    row(
        title,
        sub,
        segmented_dis(
            move || state.get(get),
            options,
            move || state.get(dis),
            move |value| state.upd(|s| set(s, value)),
        ),
    )
}

pub fn select_field(
    state: AppState,
    title: String,
    sub: String,
    get: fn(&Settings) -> String,
    options: Vec<(String, String)>,
    set: fn(&mut Settings, String),
) -> AnyView {
    row(
        title.clone(),
        sub,
        view! {
            {crate::ui::select(
                move || state.get(get),
                options,
                || false,
                title,
                move |value| state.upd(|s| set(s, value)),
            )}
        }
        .into_any(),
    )
}

pub fn range(
    state: AppState,
    title: String,
    sub: String,
    get: fn(&Settings) -> i32,
    min: i32,
    max: i32,
    step: i32,
    unit: &'static str,
    set: fn(&mut Settings, i32),
) -> AnyView {
    row(
        title.clone(),
        sub,
        view! {
            <div class="sliderWithValue">
                {slider_dis(
                    move || state.get(get),
                    min,
                    max,
                    step,
                    title,
                    || false,
                    move |value| state.upd(|s| set(s, value.clamp(min, max))),
                )}
                <span>{move || format!("{}{unit}", state.get(get))}</span>
            </div>
        }
        .into_any(),
    )
}

pub fn text_field(
    state: AppState,
    title: String,
    sub: String,
    get: fn(&Settings) -> String,
    placeholder: &'static str,
    set: fn(&mut Settings, String),
) -> AnyView {
    row(
        title,
        sub,
        view! {
            <input
                type="text"
                class="textInput"
                spellcheck="false"
                placeholder=placeholder
                prop:value=move || state.get(get)
                on:change=move |event| {
                    let value = event_target_value(&event);
                    state.upd(|s| set(s, value));
                }
            />
        }
        .into_any(),
    )
}
