//! Раздел «Внешний вид»: тема, акцент, обои (включая свои), живые обои,
//! размер значков, шрифты (включая загруженный пользователем), интерфейс.

use leptos::prelude::*;
use ruston_settings_core::settings::{FontFamily, LetterSpacing, Theme};
use wasm_bindgen_futures::spawn_local;

use crate::app::{ACCENTS, AppState, WALLPAPER_KEYS};
use crate::bridge;
use crate::icons::Icon;
use crate::ui::{card_heading, page_header, row, row_stack, segmented, slider, toggle};

const MAX_WALLPAPER_BYTES: f64 = 30.0 * 1024.0 * 1024.0;
const MAX_FONT_BYTES: f64 = 25.0 * 1024.0 * 1024.0;

fn theme_name(theme: Theme) -> &'static str {
    match theme {
        Theme::Dark => "dark",
        Theme::Light => "light",
        Theme::Auto => "auto",
    }
}

fn font_family_name(f: FontFamily) -> &'static str {
    match f {
        FontFamily::System => "system",
        FontFamily::Serif => "serif",
        FontFamily::Mono => "mono",
        FontFamily::Custom => "custom",
    }
}

fn spacing_name(s: LetterSpacing) -> &'static str {
    match s {
        LetterSpacing::Tight => "tight",
        LetterSpacing::Normal => "normal",
        LetterSpacing::Wide => "wide",
    }
}

pub fn render(state: AppState) -> AnyView {
    let wall_input: NodeRef<leptos::html::Input> = NodeRef::new();
    let font_input: NodeRef<leptos::html::Input> = NodeRef::new();

    // ---- обработчики файлов -------------------------------------------------
    let pick_wallpaper = move |_: web_sys::Event| {
        let Some(input) = wall_input.get_untracked() else {
            return;
        };
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            return;
        };
        input.set_value("");
        spawn_local(async move {
            if !file.type_().starts_with("image/") {
                state.notify(
                    state.tr("Нужен файл изображения: PNG, JPG, WebP или GIF"),
                    true,
                );
                return;
            }
            if file.size() > MAX_WALLPAPER_BYTES {
                state.notify(
                    state.tr("Файл больше 30 МБ — выберите изображение поменьше"),
                    true,
                );
                return;
            }
            let data_url = match bridge::file_to_data_url(&file).await {
                Ok(v) => v,
                Err(err) => {
                    state.notify(
                        state.trv("Не удалось сохранить обои: {err}", &[("err", &err)]),
                        true,
                    );
                    return;
                }
            };
            if let Err(err) = bridge::save_custom_wallpaper(&data_url).await {
                state.notify(
                    state.trv("Не удалось сохранить обои: {err}", &[("err", &err)]),
                    true,
                );
                return;
            }
            state.custom_wall.set(Some(data_url));
            state.upd(|s| s.appearance.custom_wallpaper = true);
            let name = file.name();
            state.notify(
                state.trv("Обои установлены: {name}", &[("name", &name)]),
                false,
            );
        });
    };

    let open_wallpaper_dialog = move |_: web_sys::MouseEvent| {
        if let Some(input) = wall_input.get_untracked() {
            input.click();
        }
    };

    let remove_wallpaper = move |_: web_sys::MouseEvent| {
        spawn_local(async move {
            match bridge::clear_custom_wallpaper().await {
                Ok(()) => {
                    state.custom_wall.set(None);
                    state.upd(|s| s.appearance.custom_wallpaper = false);
                    state.notify(state.tr("Свои обои удалены"), false);
                }
                Err(err) => state.notify(
                    state.trv("Не удалось удалить обои: {err}", &[("err", &err)]),
                    true,
                ),
            }
        });
    };

    let pick_font = move |_: web_sys::Event| {
        let Some(input) = font_input.get_untracked() else {
            return;
        };
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            return;
        };
        input.set_value("");
        spawn_local(async move {
            let name = file.name();
            let lower = name.to_lowercase();
            let mime = file.type_();
            let looks_like = lower.ends_with(".ttf")
                || lower.ends_with(".otf")
                || lower.ends_with(".woff")
                || lower.ends_with(".woff2")
                || mime.starts_with("font/")
                || mime == "application/font-woff"
                || mime == "application/octet-stream";
            if !looks_like {
                state.notify(
                    state.tr("Нужен файл шрифта: TTF, OTF, WOFF или WOFF2"),
                    true,
                );
                return;
            }
            if file.size() > MAX_FONT_BYTES {
                state.notify(
                    state.tr("Файл шрифта больше 25 МБ — выберите файл поменьше"),
                    true,
                );
                return;
            }
            let data_url = match bridge::file_to_data_url(&file).await {
                Ok(v) => v,
                Err(err) => {
                    state.notify(
                        state.trv("Не удалось сохранить шрифт: {err}", &[("err", &err)]),
                        true,
                    );
                    return;
                }
            };
            if let Err(err) = bridge::register_custom_font(&data_url).await {
                state.notify(
                    state.trv("Не удалось сохранить шрифт: {err}", &[("err", &err)]),
                    true,
                );
                return;
            }
            if let Err(err) = bridge::save_custom_font(&data_url).await {
                state.notify(
                    state.trv("Не удалось сохранить шрифт: {err}", &[("err", &err)]),
                    true,
                );
                return;
            }
            state.custom_font.set(Some(data_url));
            state.upd(|s| {
                s.appearance.font_family = FontFamily::Custom;
                s.appearance.custom_font_name = name.clone();
            });
            state.notify(
                state.trv("Шрифт установлен: {name}", &[("name", &name)]),
                false,
            );
        });
    };

    let open_font_dialog = move |_: web_sys::MouseEvent| {
        if let Some(input) = font_input.get_untracked() {
            input.click();
        }
    };

    let remove_font = move |_: web_sys::MouseEvent| {
        spawn_local(async move {
            match bridge::clear_custom_font().await {
                Ok(()) => {
                    state.custom_font.set(None);
                    state.upd(|s| {
                        if s.appearance.font_family == FontFamily::Custom {
                            s.appearance.font_family = FontFamily::System;
                        }
                        s.appearance.custom_font_name.clear();
                    });
                    state.notify(state.tr("Свой шрифт удалён"), false);
                }
                Err(err) => state.notify(
                    state.trv("Не удалось удалить шрифт: {err}", &[("err", &err)]),
                    true,
                ),
            }
        });
    };

    let tr = move |key: &str| state.tr(key);

    // ---- карточка темы/акцента/обоев ----------------------------------------
    let theme_cards = [
        ("dark", "Тёмная"),
        ("light", "Светлая"),
        ("auto", "Авто"),
    ]
    .into_iter()
    .map(|(value, label)| {
        view! {
            <button
                type="button"
                class=move || {
                    if theme_name(state.get(|s| s.appearance.theme)) == value { "themeCard on" } else { "themeCard" }
                }
                on:click=move |_| {
                    state.upd(|s| {
                        s.appearance.theme = match value {
                            "dark" => Theme::Dark,
                            "light" => Theme::Light,
                            _ => Theme::Auto,
                        };
                    });
                }
            >
                <span class=format!("themePreview {value}")>
                    <span class="tpSide"></span>
                    <span class="tpMain"><i></i><i></i><i></i></span>
                </span>
                <span class="themeName">
                    {tr(label)}
                    {move || {
                        (theme_name(state.get(|s| s.appearance.theme)) == value)
                            .then(|| view! { <Icon name="check" size=13 /> })
                    }}
                </span>
            </button>
        }
    })
    .collect_view();

    let accent_buttons = ACCENTS
        .iter()
        .enumerate()
        .map(|(index, (name, color, _))| {
            let index = index as u8;
            let color = *color;
            view! {
                <button
                    type="button"
                    class=move || {
                        if state.get(|s| s.appearance.accent) == index { "swatch on" } else { "swatch" }
                    }
                    on:click=move |_| state.upd(|s| s.appearance.accent = index)
                >
                    <span
                        class="dot"
                        style=format!("background: {color}; box-shadow: 0 0 14px {color}80;")
                    ></span>
                    {tr(name)}
                </button>
            }
        })
        .collect_view();

    let wallpaper_tiles = (0..3u8)
        .map(|index| {
            let hue = crate::app::WALLPAPER_HUES[usize::from(index)];
            view! {
                <button
                    type="button"
                    class=move || {
                        let s = state.settings.get();
                        if !s.appearance.custom_wallpaper && s.appearance.wallpaper == index {
                            "wall on"
                        } else {
                            "wall"
                        }
                    }
                    title=tr(WALLPAPER_KEYS[usize::from(index)])
                    on:click=move |_| {
                        state.upd(|s| {
                            s.appearance.wallpaper = index;
                            s.appearance.custom_wallpaper = false;
                        });
                    }
                >
                    <span class="wallThumb" style=format!("filter: hue-rotate({hue}deg);")></span>
                    <span class="wallName">{tr(WALLPAPER_KEYS[usize::from(index)])}</span>
                </button>
            }
        })
        .collect_view();

    // ---- карточка шрифтов ----------------------------------------------------
    let font_options = vec![
        ("system".to_owned(), tr("Системный")),
        ("serif".to_owned(), tr("С засечками")),
        ("mono".to_owned(), tr("Моноширинный")),
        ("custom".to_owned(), tr("Свой")),
    ];
    let spacing_options = vec![
        ("tight".to_owned(), tr("Плотное")),
        ("normal".to_owned(), tr("Обычное")),
        ("wide".to_owned(), tr("Свободное")),
    ];

    let font_custom_tools = move || {
        if state.custom_font.get().is_some() {
            view! {
                <button type="button" class="btn sm" on:click=open_font_dialog>
                    <Icon name="upload" size=14 />
                    {state.tr("Заменить файл")}
                </button>
                <button type="button" class="btn sm danger" on:click=remove_font>
                    {state.tr("Удалить")}
                </button>
            }
            .into_any()
        } else {
            view! {
                <button type="button" class="btn" on:click=open_font_dialog>
                    <Icon name="upload" size=15 />
                    {state.tr("Загрузить шрифт…")}
                </button>
            }
            .into_any()
        }
    };

    let font_custom_sub = move || {
        let name = state
            .settings
            .with(|s| s.appearance.custom_font_name.clone());
        if state.custom_font.get().is_some() {
            if name.is_empty() {
                state.tr("Шрифт загружен")
            } else {
                format!("{}: {name}", state.tr("Шрифт загружен"))
            }
        } else {
            state.tr("Загрузите файл TTF, OTF, WOFF или WOFF2 (до 25 МБ) — он станет шрифтом интерфейса.")
        }
    };

    let wall_tools = move || {
        state.custom_wall.get().is_some().then(|| {
            view! {
                <div class="wallTools">
                    <button type="button" class="linkBtn" on:click=open_wallpaper_dialog>
                        {state.tr("Заменить файл")}
                    </button>
                    <button type="button" class="linkBtn" on:click=remove_wallpaper>
                        {state.tr("Удалить")}
                    </button>
                </div>
            }
        })
    };

    let custom_wall_tile = view! {
        <button
            type="button"
            class=move || {
                let s = state.settings.get();
                if s.appearance.custom_wallpaper && state.custom_wall.get().is_some() { "wall on" } else { "wall" }
            }
            title=move || if state.custom_wall.get().is_some() { state.tr("Свои") } else { state.tr("Обои") }
            on:click=move |_| {
                if state.custom_wall.get_untracked().is_some() {
                    state.upd(|s| s.appearance.custom_wallpaper = true);
                } else if let Some(input) = wall_input.get_untracked() {
                    input.click();
                }
            }
        >
            {move || match state.custom_wall.get() {
                Some(url) => view! {
                    <span class="wallThumb" style=format!("background-image: url(\"{url}\");")></span>
                }.into_any(),
                None => view! {
                    <span class="wallThumb add"><Icon name="upload" size=16 /></span>
                }.into_any(),
            }}
            <span class="wallName">{tr("Свои")}</span>
        </button>
    };

    view! {
        {page_header(
            tr("Внешний вид"),
            tr("Тема, акцент, обои и размер значков. Изменения применяются сразу."),
        )}
        <div class="card">
            {row(
                tr("Тема оформления"),
                tr("«Авто» следует системной теме Windows, macOS или Linux."),
                view! { <div class="themePicker">{theme_cards}</div> }.into_any(),
            )}
            {row(
                tr("Акцентный цвет"),
                tr("Подсветка активных элементов, переключателей и ползунков."),
                view! { <div class="swatches">{accent_buttons}</div> }.into_any(),
            )}
            <div class="row rowStack">
                <div class="rowText">
                    <div class="rowTitle">{tr("Обои")}</div>
                    <div class="rowSub">
                        {tr("Пресеты RustonOS или своё изображение с компьютера — выбранные обои становятся фоном окна.")}
                    </div>
                </div>
                <div class="rowControl">
                    <div class="wallsWrap">
                        <div class="walls">
                            {wallpaper_tiles}
                            {custom_wall_tile}
                        </div>
                        {move || wall_tools()}
                    </div>
                </div>
                <input
                    node_ref=wall_input
                    class="fileInput"
                    type="file"
                    accept="image/png,image/jpeg,image/webp,image/gif,image/avif"
                    on:change=pick_wallpaper
                />
            </div>
            {row(
                tr("Живые обои"),
                tr("Медленное «дыхание» фона, как в прототипе RustonOS."),
                toggle(
                    move || state.get(|s| s.appearance.live_wallpaper),
                    move |v| state.upd(|s| s.appearance.live_wallpaper = v),
                ),
            )}
            {row(
                tr("Уменьшение движения"),
                tr("Отключает анимации фона, переходов и появления разделов."),
                toggle(
                    move || state.get(|s| s.appearance.reduce_motion),
                    move |v| state.upd(|s| s.appearance.reduce_motion = v),
                ),
            )}
            {row(
                tr("Размер значков"),
                tr("От 36 до 60 px — масштаб иконок в доке и меню приложений."),
                view! {
                    <div class="sliderWithValue">
                        {slider(
                            move || state.get(|s| s.appearance.icon_size),
                            36, 60, 1,
                            tr("Размер значков"),
                            move |v| state.upd(|s| s.appearance.icon_size = v),
                        )}
                        <span class="value">{move || format!("{} px", state.settings.with(|s| s.appearance.icon_size))}</span>
                    </div>
                }.into_any(),
            )}
        </div>

        <div class="card">
            {card_heading(tr("Шрифты"))}
            {row(
                tr("Шрифт интерфейса"),
                tr("Гарнитура, которой набраны все надписи в RustonOS."),
                segmented(
                    move || font_family_name(state.get(|s| s.appearance.font_family)).to_owned(),
                    font_options,
                    move |value| {
                        if value == "custom" && state.custom_font.get_untracked().is_none() {
                            if let Some(input) = font_input.get_untracked() {
                                input.click();
                            }
                            return;
                        }
                        let family = match value.as_str() {
                            "serif" => FontFamily::Serif,
                            "mono" => FontFamily::Mono,
                            "custom" => FontFamily::Custom,
                            _ => FontFamily::System,
                        };
                        state.upd(|s| s.appearance.font_family = family);
                    },
                ),
            )}
            <div class="row">
                <div class="rowText">
                    <div class="rowTitle">{tr("Свой шрифт")}</div>
                    <div class="rowSub">{move || font_custom_sub()}</div>
                </div>
                <div class="rowControl">
                    {move || font_custom_tools()}
                    <input
                        node_ref=font_input
                        class="fileInput"
                        type="file"
                        accept=".ttf,.otf,.woff,.woff2,font/ttf,font/otf,font/woff,font/woff2"
                        on:change=pick_font
                    />
                </div>
            </div>
            {row_stack(
                tr("Размер шрифта"),
                tr("Масштаб текста во всём интерфейсе — от 90 до 120 %."),
                view! {
                    <div class="sliderWithValue">
                        {slider(
                            move || state.get(|s| s.appearance.font_scale),
                            90, 120, 5,
                            tr("Размер шрифта"),
                            move |v| state.upd(|s| s.appearance.font_scale = v),
                        )}
                        <span class="value">{move || format!("{}%", state.settings.with(|s| s.appearance.font_scale))}</span>
                        {segmented(
                            move || state.get(|s| s.appearance.font_scale).to_string(),
                            [90, 100, 110, 120]
                                .into_iter()
                                .map(|v| (v.to_string(), v.to_string()))
                                .collect(),
                            move |value| {
                                if let Ok(v) = value.parse::<i32>() {
                                    state.upd(|s| s.appearance.font_scale = v);
                                }
                            },
                        )}
                    </div>
                }.into_any(),
            )}
            {row(
                tr("Межбуквенное расстояние"),
                tr("Плотнее — больше текста помещается, свободнее — легче читать."),
                segmented(
                    move || spacing_name(state.get(|s| s.appearance.letter_spacing)).to_owned(),
                    spacing_options,
                    move |value| {
                        state.upd(|s| {
                            s.appearance.letter_spacing = match value.as_str() {
                                "tight" => LetterSpacing::Tight,
                                "wide" => LetterSpacing::Wide,
                                _ => LetterSpacing::Normal,
                            };
                        });
                    },
                ),
            )}
            <div class="fontSample">
                {tr("Съешь же ещё этих мягких французских булок, да выпей чаю.")}
                <span>"RustonOS · 0123456789 · Fast. Native. Intelligent."</span>
            </div>
        </div>

        <div class="card">
            {card_heading(tr("Интерфейс"))}
            {row(
                tr("Эффект стекла"),
                tr("Размытие и полупрозрачность панелей. Выключите для сплошных панелей."),
                toggle(
                    move || state.get(|s| s.appearance.glass),
                    move |v| state.upd(|s| s.appearance.glass = v),
                ),
            )}
            {row(
                tr("Компактный режим"),
                tr("Меньше отступов — больше настроек помещается на экране."),
                toggle(
                    move || state.get(|s| s.appearance.compact),
                    move |v| state.upd(|s| s.appearance.compact = v),
                ),
            )}
        </div>
    }
    .into_any()
}
