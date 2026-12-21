//! Общие элементы управления и разметки для разделов настроек.

use leptos::prelude::*;

use crate::icons::Icon;

/// Переключатель-тумблер (`role="switch"`).
pub fn toggle<F, S>(checked: F, set: S) -> AnyView
where
    F: Fn() -> bool + Copy + Send + Sync + 'static,
    S: Fn(bool) + Copy + Send + Sync + 'static,
{
    view! {
        <button
            type="button"
            role="switch"
            class=move || if checked() { "toggle on" } else { "toggle" }
            aria-checked=move || checked().to_string()
            on:click=move |_| set(!checked())
        >
            <span class="knob"></span>
        </button>
    }
    .into_any()
}

/// Тумблер с возможностью блокировки.
pub fn toggle_dis<F, S, D>(checked: F, disabled: D, set: S) -> AnyView
where
    F: Fn() -> bool + Copy + Send + Sync + 'static,
    S: Fn(bool) + Copy + Send + Sync + 'static,
    D: Fn() -> bool + Copy + Send + Sync + 'static,
{
    view! {
        <button
            type="button"
            role="switch"
            class=move || if checked() { "toggle on" } else { "toggle" }
            aria-checked=move || checked().to_string()
            disabled=disabled
            on:click=move |_| set(!checked())
        >
            <span class="knob"></span>
        </button>
    }
    .into_any()
}

/// Сегментированный переключатель: `options` — список (значение, подпись).
pub fn segmented<F, S>(value: F, options: Vec<(String, String)>, set: S) -> AnyView
where
    F: Fn() -> String + Copy + Send + Sync + 'static,
    S: Fn(String) + Copy + Send + Sync + 'static,
{
    segmented_dis(value, options, || false, set)
}

/// Сегментированный переключатель с блокировкой.
pub fn segmented_dis<F, S, D>(
    value: F,
    options: Vec<(String, String)>,
    disabled: D,
    set: S,
) -> AnyView
where
    F: Fn() -> String + Copy + Send + Sync + 'static,
    S: Fn(String) + Copy + Send + Sync + 'static,
    D: Fn() -> bool + Copy + Send + Sync + 'static,
{
    let buttons = options
        .into_iter()
        .map(|(option_value, label)| {
            let current = option_value.clone();
            let target = option_value;
            view! {
                <button
                    type="button"
                    disabled=disabled
                    class=move || if value() == current { "on" } else { "" }
                    on:click=move |_| set(target.clone())
                >
                    {label}
                </button>
            }
        })
        .collect_view();
    view! {
        <div class=move || if disabled() { "segmented isDisabled" } else { "segmented" }>
            {buttons}
        </div>
    }
    .into_any()
}

/// Ползунок 0..=100 и произвольного диапазона с подписью для скринридеров.
pub fn slider_dis<F, S, D>(
    value: F,
    min: i32,
    max: i32,
    step: i32,
    label: String,
    disabled: D,
    set: S,
) -> AnyView
where
    F: Fn() -> i32 + Copy + Send + Sync + 'static,
    S: Fn(i32) + Copy + Send + Sync + 'static,
    D: Fn() -> bool + Copy + Send + Sync + 'static,
{
    let span = i64::from((max - min).max(1));
    view! {
        <input
            type="range"
            class="slider"
            aria-label=label
            min=min.to_string()
            max=max.to_string()
            step=step.to_string()
            prop:value=move || value().to_string()
            disabled=disabled
            style=move || {
                let pct = (f64::from(value() - min) / span as f64 * 100.0).clamp(0.0, 100.0);
                format!("--fill: {pct:.1}%")
            }
            on:input=move |event| {
                if let Ok(v) = event_target_value(&event).parse::<i32>() {
                    set(v.clamp(min, max));
                }
            }
        />
    }
    .into_any()
}

pub fn slider<F, S>(value: F, min: i32, max: i32, step: i32, label: String, set: S) -> AnyView
where
    F: Fn() -> i32 + Copy + Send + Sync + 'static,
    S: Fn(i32) + Copy + Send + Sync + 'static,
{
    slider_dis(value, min, max, step, label, || false, set)
}

/// Выпадающий список со статичными вариантами.
pub fn select<F, S, D>(
    value: F,
    options: Vec<(String, String)>,
    disabled: D,
    label: String,
    set: S,
) -> AnyView
where
    F: Fn() -> String + Copy + Send + Sync + 'static,
    S: Fn(String) + Copy + Send + Sync + 'static,
    D: Fn() -> bool + Copy + Send + Sync + 'static,
{
    let option_views = options
        .into_iter()
        .map(|(option_value, text)| {
            view! { <option value=option_value.clone()>{text}</option> }
        })
        .collect_view();
    view! {
        <select
            class="select"
            aria-label=label
            prop:value=value
            disabled=disabled
            on:change=move |event| set(event_target_value(&event))
        >
            {option_views}
        </select>
    }
    .into_any()
}

pub fn page_header(title: String, sub: String) -> AnyView {
    view! {
        <div class="pageHead">
            <h1>{title}</h1>
            <p>{sub}</p>
        </div>
    }
    .into_any()
}

pub fn row(title: String, sub: String, control: AnyView) -> AnyView {
    view! {
        <div class="row">
            <div class="rowText">
                <div class="rowTitle">{title}</div>
                <div class="rowSub">{sub}</div>
            </div>
            <div class="rowControl">{control}</div>
        </div>
    }
    .into_any()
}

pub fn row_stack(title: String, sub: String, control: AnyView) -> AnyView {
    view! {
        <div class="row rowStack">
            <div class="rowText">
                <div class="rowTitle">{title}</div>
                <div class="rowSub">{sub}</div>
            </div>
            <div class="rowControl">{control}</div>
        </div>
    }
    .into_any()
}

pub fn note(icon: &'static str, strong: Option<String>, text: String) -> AnyView {
    view! {
        <div class="note">
            <Icon name=icon />
            <div>
                {strong.map(|s| view! { <b>{s}</b> " " })}
                {text}
            </div>
        </div>
    }
    .into_any()
}

pub fn card_heading(text: String) -> AnyView {
    view! { <div class="cardHeading">{text}</div> }.into_any()
}
