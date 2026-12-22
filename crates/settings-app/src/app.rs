//! Корень приложения: состояние, загрузка/сохранение настроек, оболочка окна,
//! сайдбар с поиском, переключение разделов, тосты и встроенный режим RustonOS.

use leptos::prelude::*;
use ruston_settings_core::regions::city_by_id;
use ruston_settings_core::settings::{Settings, Theme, UiLang, sanitize};
use ruston_settings_core::{translate, translate_vars};
use serde_json::{Value, json};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;

use crate::bridge::{self, SystemInfo};
use crate::icons::Icon;
use crate::sections;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionId {
    Appearance,
    Desktop,
    Taskbar,
    Widgets,
    Display,
    Sound,
    Accessibility,
    Language,
    Applications,
    Notifications,
    DateTime,
    Privacy,
    Shortcuts,
    Storage,
    Power,
    Updates,
    Advanced,
    About,
    Backup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveState {
    Saving,
    Saved,
    Error,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Toast {
    pub text: String,
    pub err: bool,
}

/// Цвета акцентов и оттенки обоев (как в прототипе RustonOS).
pub const ACCENTS: [(&str, &str, i32); 3] = [
    ("Закат", "#ffa476", 0),
    ("Рассвет", "#72d9ff", 190),
    ("Сирень", "#d7a1ff", 290),
];
pub const WALLPAPER_HUES: [i32; 3] = [0, 190, 290];
pub const WALLPAPER_KEYS: [&str; 3] = ["Закат", "Рассвет", "Сирень"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetupInfo {
    pub installed: i32,
    pub total: i32,
    pub preset: String,
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub settings: RwSignal<Settings>,
    pub lang: RwSignal<UiLang>,
    pub loaded: RwSignal<bool>,
    pub info: RwSignal<Option<SystemInfo>>,
    pub setup_info: RwSignal<Option<SetupInfo>>,
    pub custom_wall: RwSignal<Option<String>>,
    pub custom_font: RwSignal<Option<String>>,
    pub wall_lum: RwSignal<Option<f64>>,
    pub section: RwSignal<SectionId>,
    pub query: RwSignal<String>,
    pub save: RwSignal<SaveState>,
    pub toast: RwSignal<Option<Toast>>,
    pub win_max: RwSignal<bool>,
    pub embedded: bool,
}

impl AppState {
    pub fn new(embedded: bool) -> Self {
        Self {
            settings: RwSignal::new(Settings::default()),
            lang: RwSignal::new(UiLang::Ru),
            loaded: RwSignal::new(false),
            info: RwSignal::new(None),
            setup_info: RwSignal::new(None),
            custom_wall: RwSignal::new(None),
            custom_font: RwSignal::new(None),
            wall_lum: RwSignal::new(None),
            section: RwSignal::new(SectionId::Appearance),
            query: RwSignal::new(String::new()),
            save: RwSignal::new(SaveState::Saved),
            toast: RwSignal::new(None),
            win_max: RwSignal::new(false),
            embedded,
        }
    }

    /// Чтение настроек с подпиской: реактивные замыкания разделов
    /// (классы кнопок, значения переключателей, предпросмотры) обновляются
    /// сразу после `upd`, в том числе в отдельном exe без моста RustonOS.
    pub fn get<T>(self, f: impl FnOnce(&Settings) -> T) -> T {
        self.settings.with(f)
    }

    /// Изменить настройки в реактивном месте (чтение `settings` подписывает).
    pub fn upd(self, f: impl FnOnce(&mut Settings)) {
        self.settings.update(f);
    }

    pub fn tr(self, key: &str) -> String {
        translate(self.lang.with_untracked(|l| *l), key)
    }

    pub fn trv(self, key: &str, vars: &[(&str, &str)]) -> String {
        translate_vars(self.lang.with_untracked(|l| *l), key, vars)
    }

    pub fn notify(self, text: String, err: bool) {
        self.toast.set(Some(Toast { text, err }));
        let toast = self.toast;
        let sequence = self.toast_seq();
        let callback = Closure::once_into_js(move || {
            let current = state_toast_seq();
            if current == sequence {
                toast.set(None);
            }
        });
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.unchecked_ref::<js_sys::Function>(),
                3600,
            );
        }
    }

    fn toast_seq(self) -> u32 {
        state_toast_seq_bump()
    }

    pub fn set_language(self, next: UiLang) {
        self.settings.update(|s| s.language = next);
        self.lang.set(next);
    }

    /// Запуск приложения: слушатель встроенного режима, загрузка данных,
    /// подписки на сохранение, яркость обоев и регистрацию шрифта.
    pub fn boot(self) {
        if self.embedded {
            self.install_embed_listener();
        }
        spawn_local(async move {
            let raw = bridge::load_settings().await;
            let info = bridge::system_info().await;
            let wall = bridge::load_custom_wallpaper().await;
            let font = bridge::load_custom_font().await;
            let parsed = raw.as_ref().map_or_else(Settings::default, sanitize);
            self.lang.set(parsed.language);
            self.settings.set(parsed);
            self.info.set(Some(info));
            self.custom_wall.set(wall);
            self.custom_font.set(font);
            self.loaded.set(true);
            if self.embedded {
                bridge::post_to_parent(&json!({ "type": "ruston-settings:ready" }));
            }
            if bridge::is_tauri() {
                bridge::win_is_maximized(move |max| self.win_max.set(max));
                let state = self;
                let on_resize = Closure::<dyn FnMut()>::new(move || {
                    bridge::win_is_maximized(move |max| state.win_max.set(max));
                });
                if let Some(window) = web_sys::window() {
                    let _ = window.add_event_listener_with_callback(
                        "resize",
                        on_resize.as_ref().unchecked_ref(),
                    );
                }
                on_resize.forget();
            }
        });

        // Сохранение изменений (и отправка их оболочке во встроенном режиме).
        let last = StoredValue::new(None::<Settings>);
        Effect::new(move |_| {
            let loaded = self.loaded.get();
            let current = self.settings.get();
            if !loaded {
                last.set_value(Some(current));
                return;
            }
            let changed = last.with_value(|prev| prev.as_ref() != Some(&current));
            last.set_value(Some(current.clone()));
            if !changed {
                return;
            }
            self.save.set(SaveState::Saving);
            let snapshot = current.clone();
            spawn_local(async move {
                match bridge::save_settings(&snapshot).await {
                    Ok(()) => self.save.set(SaveState::Saved),
                    Err(_) => self.save.set(SaveState::Error),
                }
            });
            if self.embedded {
                bridge::post_to_parent(&json!({
                    "type": "ruston-settings:change",
                    "payload": build_host_payload(&current),
                }));
            }
        });

        // Средняя яркость своих обоев.
        Effect::new(move |_| {
            let wall = self.custom_wall.get();
            match wall {
                None => self.wall_lum.set(None),
                Some(url) => {
                    self.wall_lum.set(None);
                    spawn_local(async move {
                        let lum = bridge::wallpaper_luminance(&url).await;
                        if self.custom_wall.get_untracked().as_deref() == Some(url.as_str()) {
                            self.wall_lum.set(lum);
                        }
                    });
                }
            }
        });

        // Регистрация загруженного шрифта.
        Effect::new(move |_| {
            let font = self.custom_font.get();
            if let Some(url) = font {
                spawn_local(async move {
                    let _ = bridge::register_custom_font(&url).await;
                });
            }
        });
    }

    fn install_embed_listener(self) {
        let listener = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(
            move |event: web_sys::MessageEvent| {
                let Some(window) = web_sys::window() else {
                    return;
                };
                let Ok(Some(parent)) = window.parent() else {
                    return;
                };
                let parent: JsValue = parent.into();
                let Some(source) = event.source() else {
                    return;
                };
                if !js_sys::Object::is(&parent.unchecked_into::<js_sys::Object>(), &source) {
                    return;
                }
                let origin = window.location().origin().unwrap_or_default();
                if !origin.is_empty() && origin != "null" && event.origin() != origin {
                    return;
                }
                let Ok(data) = serde_wasm_bindgen::from_value::<Value>(event.data()) else {
                    return;
                };
                let kind = data.get("type").and_then(Value::as_str).unwrap_or_default();
                if kind != "ruston-settings:init" && kind != "ruston-settings:sync" {
                    return;
                }
                if let Some(payload) = data.get("payload") {
                    self.apply_host_payload(payload);
                }
            },
        );
        if let Some(window) = web_sys::window() {
            let _ = window
                .add_event_listener_with_callback("message", listener.as_ref().unchecked_ref());
        }
        listener.forget();
    }

    fn apply_host_payload(self, payload: &Value) {
        let mut next_lang: Option<UiLang> = None;
        self.settings.update(|s| {
            if let Some(lang) = payload
                .get("language")
                .and_then(|v| serde_json::from_value::<UiLang>(v.clone()).ok())
            {
                s.language = lang;
                next_lang = Some(lang);
            }
            if let Some(theme) = payload.get("theme").and_then(Value::as_str) {
                s.appearance.theme = match theme {
                    "light" => Theme::Light,
                    "dark" => Theme::Dark,
                    _ => s.appearance.theme,
                };
            }
            if let Some(accent) = payload.get("accent").and_then(Value::as_f64) {
                s.appearance.accent = accent.round().clamp(0.0, 2.0) as u8;
            }
            if let Some(v) = payload.get("liveWallpaper").and_then(Value::as_bool) {
                s.appearance.live_wallpaper = v;
            }
            if let Some(v) = payload.get("iconSize").and_then(Value::as_f64) {
                s.appearance.icon_size = v.round().clamp(36.0, 60.0) as i32;
            }
            if let Some(v) = payload.get("volume").and_then(Value::as_f64) {
                s.sound.volume = v.round().clamp(0.0, 100.0) as i32;
            }
            if let Some(v) = payload.get("brightness").and_then(Value::as_f64) {
                s.display.brightness = v.round().clamp(20.0, 100.0) as i32;
            }
            if let Some(taskbar) = payload.get("taskbar") {
                s.taskbar = ruston_settings_core::sanitize_taskbar(Some(taskbar));
            }
            if let Some(zone) = payload.get("clockZone") {
                if let Some(id) = zone.as_str().filter(|id| !id.is_empty()) {
                    if let Some(city) = city_by_id(id) {
                        s.region.country = city.country.to_owned();
                        s.region.city = city.id.to_owned();
                    } else {
                        s.region.country.clear();
                        s.region.city.clear();
                    }
                } else {
                    s.region.country.clear();
                    s.region.city.clear();
                }
            }
        });
        if let (Some(installed), Some(total)) = (
            payload.get("installedCount").and_then(Value::as_i64),
            payload.get("catalogTotal").and_then(Value::as_i64),
        ) {
            let preset = payload
                .get("installedPreset")
                .and_then(Value::as_str)
                .unwrap_or("custom")
                .chars()
                .take(24)
                .collect::<String>();
            self.setup_info.set(Some(SetupInfo {
                installed: installed.clamp(0, 100_000) as i32,
                total: total.clamp(0, 100_000) as i32,
                preset,
            }));
        }
        if let Some(lang) = next_lang {
            self.lang.set(lang);
        }
    }
}

fn build_ui_payload(s: &Settings) -> Value {
    let a = &s.appearance;
    let d = &s.desktop;
    let dsp = &s.display;
    let n = &s.notifications;
    let dt = &s.date_time;
    let ac = &s.accessibility;
    let sc = &s.shortcuts;
    let w = &s.widgets;
    let adv = &s.advanced;
    json!({
        "appearance": {
            "accentMode": a.accent_mode,
            "accentCustom": a.accent_custom,
            "radius": a.radius,
            "blur": a.blur,
            "opacity": a.opacity,
            "density": a.density,
            "animationSpeed": a.animation_speed,
            "windowOpenStyle": a.window_open_style,
            "inactiveOpacity": a.inactive_opacity,
            "titlebarStyle": a.titlebar_style,
            "titlebarButtons": a.titlebar_buttons,
            "wallpaperFit": a.wallpaper_fit,
            "wallpaperDim": a.wallpaper_dim,
            "wallpaperBlur": a.wallpaper_blur,
            "wallpaperVignette": a.wallpaper_vignette,
            "iconShape": a.icon_shape,
            "reduceMotion": a.reduce_motion,
        },
        "desktop": {
            "showShortcuts": d.show_shortcuts,
            "shortcutSide": d.shortcut_side,
            "shortcutsSingleClick": d.shortcuts_single_click,
            "doubleClickTitle": d.double_click_title,
            "focusFollowsMouse": d.focus_follows_mouse,
            "scrollSwitch": d.scroll_switch,
            "edgeSnap": d.edge_snap,
            "hotCorners": d.hot_corners,
            "hotCornerTL": d.hot_corner_tl,
            "hotCornerTR": d.hot_corner_tr,
            "hotCornerBL": d.hot_corner_bl,
            "hotCornerBR": d.hot_corner_br,
        },
        "display": {
            "brightness": dsp.brightness,
            "contrast": dsp.contrast,
            "saturation": dsp.saturation,
            "gamma": dsp.gamma,
            "nightLight": dsp.night_light,
            "nightWarmth": dsp.night_warmth,
            "nightSchedule": dsp.night_schedule,
            "nightStart": dsp.night_start,
            "nightEnd": dsp.night_end,
            "colorFilter": dsp.color_filter,
            "screensaver": dsp.screensaver,
            "screensaverTimeout": dsp.screensaver_timeout,
            "screensaverStyle": dsp.screensaver_style,
        },
        "notifications": {
            "toasts": n.toasts,
            "sound": n.sound,
            "dnd": n.dnd,
            "position": n.position,
            "opacity": n.opacity,
            "animation": n.animation,
            "showPreview": n.show_preview,
            "toastDuration": n.toast_duration,
            "fullscreenDnd": n.fullscreen_dnd,
            "dndSchedule": n.dnd_schedule,
            "dndStart": n.dnd_start,
            "dndEnd": n.dnd_end,
            "badge": n.badge,
            "badgeStyle": n.badge_style,
        },
        "dateTime": {
            "format": dt.format,
            "seconds": dt.seconds,
            "firstDay": dt.first_day,
            "dateFormat": dt.date_format,
            "panelClock": dt.panel_clock,
            "timezoneOverride": dt.timezone_override,
        },
        "accessibility": {
            "highContrast": ac.high_contrast,
            "textScale": ac.text_scale,
            "cursorSize": ac.cursor_size,
            "underlineLinks": ac.underline_links,
            "alwaysFocus": ac.always_focus,
            "focusRing": ac.focus_ring,
            "reduceTransparency": ac.reduce_transparency,
            "reduceAnimations": ac.reduce_animations,
            "stickyKeys": ac.sticky_keys,
            "filterKeys": ac.filter_keys,
            "onScreenKeyboard": ac.on_screen_keyboard,
            "screenReader": ac.screen_reader,
            "flashReduction": ac.flash_reduction,
            "scrollbarAlways": ac.scrollbar_always,
            "largerTargets": ac.larger_targets,
        },
        "shortcuts": {
            "enabled": sc.enabled,
            "repeatKeys": sc.repeat_keys,
            "wheelSwitch": sc.wheel_switch,
            "aiAssistant": sc.ai_assistant,
            "search": sc.search,
            "appsMenu": sc.apps_menu,
            "quickSettings": sc.quick_settings,
            "settings": sc.settings,
            "files": sc.files,
            "terminal": sc.terminal,
            "calendar": sc.calendar,
            "notifications": sc.notifications,
            "showDesktop": sc.show_desktop,
            "nextWorkspace": sc.next_workspace,
            "prevWorkspace": sc.prev_workspace,
            "maximize": sc.maximize,
            "minimize": sc.minimize,
            "tileLeft": sc.tile_left,
            "tileRight": sc.tile_right,
            "privateHotkey": sc.private_hotkey,
            "clipboard": sc.clipboard,
            "screenshot": sc.screenshot,
        },
        "widgets": {
            "enabled": w.enabled,
            "snapToGrid": w.snap_to_grid,
            "gridSize": w.grid_size,
            "opacity": w.opacity,
            "monitorEnabled": w.monitor_enabled,
            "monitorX": w.monitor_x,
            "monitorY": w.monitor_y,
            "monitorSize": w.monitor_size,
            "monitorCpu": w.monitor_cpu,
            "monitorMemory": w.monitor_memory,
            "monitorDisk": w.monitor_disk,
            "monitorNetwork": w.monitor_network,
            "monitorRefresh": w.monitor_refresh,
            "notesEnabled": w.notes_enabled,
            "notesText": w.notes_text,
            "notesX": w.notes_x,
            "notesY": w.notes_y,
            "notesSize": w.notes_size,
            "calendarEnabled": w.calendar_enabled,
            "calendarX": w.calendar_x,
            "calendarY": w.calendar_y,
            "calendarSize": w.calendar_size,
        },
        "advanced": {
            "fpsOverlay": adv.fps_overlay,
            "layoutDebug": adv.layout_debug,
            "slowAnimations": adv.slow_animations,
            "simulateOffline": adv.simulate_offline,
            "simulateLowBattery": adv.simulate_low_battery,
            "hardwareAcceleration": adv.hardware_acceleration,
            "experimentalWidgets": adv.experimental_widgets,
        },
    })
}

fn build_host_payload(s: &Settings) -> Value {
    json!({
        "language": s.language,
        "theme": if s.appearance.theme == Theme::Light { "light" } else { "dark" },
        "accent": s.appearance.accent,
        "liveWallpaper": s.appearance.live_wallpaper,
        "iconSize": s.appearance.icon_size,
        "volume": s.sound.volume,
        "brightness": s.display.brightness,
        "taskbar": s.taskbar,
        "ui": build_ui_payload(s),
        "clockZone": if s.region.city.is_empty() { Value::Null } else { Value::String(s.region.city.clone()) },
    })
}

thread_local! {
    static TOAST_SEQ: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn state_toast_seq_bump() -> u32 {
    TOAST_SEQ.with(|seq| {
        let next = seq.get().wrapping_add(1);
        seq.set(next);
        next
    })
}

fn state_toast_seq() -> u32 {
    TOAST_SEQ.with(std::cell::Cell::get)
}

struct NavItem {
    id: SectionId,
    label: &'static str,
    icon: &'static str,
    keywords: &'static str,
}

const NAV: [(&str, &[NavItem]); 3] = [
    (
        "Персонализация",
        &[
            NavItem {
                id: SectionId::Appearance,
                label: "Внешний вид",
                icon: "palette",
                keywords: "тема тёмная светлая авто акцент цвет обои заставка живые значки размер шрифт шрифты анимация движение стекло компактный theme appearance font wallpaper",
            },
            NavItem {
                id: SectionId::Desktop,
                label: "Рабочий стол",
                icon: "layout-grid",
                keywords: "столы рабочие столы окна док desktop workspaces",
            },
            NavItem {
                id: SectionId::Taskbar,
                label: "Панель задач",
                icon: "panel-bottom",
                keywords: "панель задач трей пуск start иконка позиция верх низ лево право док панель уведомлений taskbar tray dock",
            },
            NavItem {
                id: SectionId::Widgets,
                label: "Виджеты",
                icon: "activity",
                keywords: "виджеты монитор системный заметки календарь рабочий стол widgets notes monitor calendar",
            },
            NavItem {
                id: SectionId::Display,
                label: "Экран",
                icon: "monitor",
                keywords: "яркость монитор ночной свет дисплей контраст насыщенность фильтр заставка display brightness",
            },
            NavItem {
                id: SectionId::Sound,
                label: "Звук",
                icon: "volume",
                keywords: "громкость звук mute без звука динамики звуковая тема эквалайзер микрофон sound volume equalizer",
            },
            NavItem {
                id: SectionId::Accessibility,
                label: "Специальные возможности",
                icon: "activity",
                keywords: "доступность контраст масштаб шрифт курсор анимации клавиатура accessibility contrast",
            },
        ],
    ),
    (
        "Система",
        &[
            NavItem {
                id: SectionId::Language,
                label: "Язык и регион",
                icon: "globe",
                keywords: "язык страна город регион часовой пояс время locale language country city region timezone",
            },
            NavItem {
                id: SectionId::Applications,
                label: "Приложения",
                icon: "package",
                keywords: "приложения программы удалить установить отключить включить автозагрузка автозапуск восстановить стандартные apps",
            },
            NavItem {
                id: SectionId::Notifications,
                label: "Уведомления",
                icon: "bell",
                keywords: "уведомления тосты не беспокоить звук история колокольчик notifications",
            },
            NavItem {
                id: SectionId::DateTime,
                label: "Дата и время",
                icon: "clock",
                keywords: "дата время часы формат 24 12 секунды неделя часовой пояс date time",
            },
            NavItem {
                id: SectionId::Privacy,
                label: "Конфиденциальность",
                icon: "lock",
                keywords: "приватность буфер обмена clipboard данные телеметрия история права privacy",
            },
            NavItem {
                id: SectionId::Shortcuts,
                label: "Клавиши и мышь",
                icon: "layout-grid",
                keywords: "горячие клавиши сочетания мышь жесты колесо shortcuts keyboard mouse",
            },
            NavItem {
                id: SectionId::Storage,
                label: "Файлы и хранилище",
                icon: "folder",
                keywords: "файлы папки корзина хранилище сортировка скрытые расширения storage trash",
            },
        ],
    ),
    (
        "Обслуживание",
        &[
            NavItem {
                id: SectionId::Power,
                label: "Питание и батарея",
                icon: "power",
                keywords: "питание батарея энергия сон гибернация зарядка крышка power battery",
            },
            NavItem {
                id: SectionId::Updates,
                label: "Обновления",
                icon: "download",
                keywords: "обновления канал бета проверка автообновление updates channel beta",
            },
            NavItem {
                id: SectionId::Advanced,
                label: "Дополнительно",
                icon: "code",
                keywords: "разработчику отладка fps сетка логи симуляция эксперименты advanced debug",
            },
            NavItem {
                id: SectionId::About,
                label: "О системе",
                icon: "info",
                keywords: "о системе версия ядро железо процессор память rustonos about",
            },
            NavItem {
                id: SectionId::Backup,
                label: "Резервная копия",
                icon: "rotate-ccw",
                keywords: "экспорт импорт сброс копия backup json восстановление restore reset",
            },
        ],
    ),
];

#[component]
pub fn Root() -> impl IntoView {
    let state = AppState::new(bridge::is_embedded());
    provide_context(state);
    Effect::new(move |_| {
        state.boot();
    });
    view! {
        <Show
            when=move || state.loaded.get()
            fallback=move || {
                view! {
                    <div class="splash">
                        <div class="splashIn">
                            <div class="splashIcon">
                                <img src="./assets/icon.png" alt="" />
                            </div>
                            <p>"Ruston Settings"</p>
                        </div>
                    </div>
                }
            }
        >
            <Shell />
        </Show>
    }
}

#[component]
fn Shell() -> impl IntoView {
    let state = expect_context::<AppState>();
    // Полная перерисовка оболочки только при смене языка (остальные значения
    // обновляются точечно реактивными замыканиями и не ломают ввод).
    move || {
        let _ = state.lang.get();
        shell_body(state)
    }
}

fn prefers_light() -> bool {
    bridge::prefers_light()
}

fn resolved_light(state: AppState) -> bool {
    let theme = state.settings.with(|s| s.appearance.theme);
    match theme {
        Theme::Light => true,
        Theme::Dark => false,
        Theme::Auto => prefers_light(),
    }
}

fn app_class(state: AppState) -> String {
    let custom = state.settings.with(|s| s.appearance.custom_wallpaper);
    let tone = if custom {
        match state.wall_lum.get() {
            Some(l) if l > 0.52 => " wall-bright",
            Some(l) if l < 0.3 => " wall-dark",
            _ => "",
        }
    } else {
        ""
    };
    let (font, glass, compact, reduce) = state.settings.with(|s| {
        let a = &s.appearance;
        let font = match a.font_family {
            ruston_settings_core::settings::FontFamily::Custom
                if state.custom_font.get_untracked().is_some() =>
            {
                "font-custom"
            }
            ruston_settings_core::settings::FontFamily::Serif => "font-serif",
            ruston_settings_core::settings::FontFamily::Mono => "font-mono",
            _ => "",
        };
        (font, a.glass, a.compact, a.reduce_motion)
    });
    let is_light = resolved_light(state);
    format!(
        "app {}{tone} {font} {}{}{}{}",
        if is_light { "light" } else { "" },
        if glass { "" } else { "no-glass" },
        if compact { "compact" } else { "" },
        if reduce { "reduce" } else { "" },
        if state.embedded { "embed" } else { "" },
    )
}

fn app_style(state: AppState) -> String {
    state.settings.with(|s| {
        let a = &s.appearance;
        let accent = ACCENTS[a.accent.min(2) as usize].1;
        let warmth = if s.display.night_light {
            f64::from(s.display.night_warmth) / 100.0
        } else {
            0.0
        };
        let tracking = match a.letter_spacing {
            ruston_settings_core::settings::LetterSpacing::Tight => "-0.012em",
            ruston_settings_core::settings::LetterSpacing::Wide => "0.02em",
            ruston_settings_core::settings::LetterSpacing::Normal => "0em",
        };
        format!(
            "--accent: {accent}; --app-brightness: {:.2}; --app-warmth: {warmth:.2}; --font-scale: {:.2}; --tracking: {tracking};",
            f64::from(s.display.brightness) / 100.0,
            f64::from(a.font_scale) / 100.0,
        )
    })
}

fn backdrop_class(state: AppState) -> &'static str {
    let live = state
        .settings
        .with(|s| s.appearance.live_wallpaper && !s.appearance.reduce_motion);
    if live { "backdrop live" } else { "backdrop" }
}

fn backdrop_style(state: AppState) -> String {
    let custom = state.settings.with(|s| s.appearance.custom_wallpaper);
    let light = resolved_light(state);
    if custom {
        if let Some(url) = state.custom_wall.get() {
            let lum = state.wall_lum.get().unwrap_or(0.4);
            let brightness = if light {
                1.0
            } else {
                (0.8 - lum * 0.1).max(0.48)
            };
            return format!(
                "background-image: url(\"{url}\"); filter: brightness({brightness:.2}) saturate(1.04);"
            );
        }
    }
    let hue = state
        .settings
        .with(|s| WALLPAPER_HUES[s.appearance.wallpaper.min(2) as usize]);
    let brightness = if light { 1.02 } else { 0.64 };
    format!("filter: hue-rotate({hue}deg) brightness({brightness:.2}) saturate(1.08);")
}

fn shell_body(state: AppState) -> AnyView {
    view! {
        <main class=move || app_class(state) style=move || app_style(state)>
            <div class=move || backdrop_class(state) style=move || backdrop_style(state)></div>
            <div class="veil"></div>
            {(!state.embedded).then(|| titlebar(state))}
            <div class="body">
                <aside class="sidebar">{sidebar(state)}</aside>
                <section class="content">
                    {move || {
                        let section = state.section.get();
                        view! { <div class="scroll">{sections::render(state, section)}</div> }
                            .into_any()
                    }}
                </section>
            </div>
            {move || {
                state.toast.get().map(|toast| {
                    view! {
                        <div class=if toast.err { "toast err" } else { "toast" } role="status">
                            {toast.text}
                        </div>
                    }
                })
            }}
        </main>
    }
    .into_any()
}

fn titlebar(state: AppState) -> AnyView {
    let toggle_max = move || {
        bridge::win_toggle_maximize();
        let callback = Closure::once_into_js(move || {
            bridge::win_is_maximized(move |max| state.win_max.set(max));
        });
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.unchecked_ref::<js_sys::Function>(),
                70,
            );
        }
    };
    view! {
        <header
            class="titlebar"
            on:mousedown=move |event: web_sys::MouseEvent| {
                if event.button() != 0 || event.detail() >= 2 {
                    return;
                }
                let on_button = event
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    .and_then(|el| el.closest("button").ok().flatten())
                    .is_some();
                if !on_button {
                    bridge::win_start_dragging();
                }
            }
            on:dblclick=move |event: web_sys::MouseEvent| {
                let on_button = event
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    .and_then(|el| el.closest("button").ok().flatten())
                    .is_some();
                if !on_button {
                    toggle_max();
                }
            }
        >
            <div class="brand">
                <img class="brandLogo" src="./assets/icon.png" alt="" />
                <b>"Settings"</b>
            </div>
            <div class="grow"></div>
            <span class=move || match state.save.get() {
                SaveState::Saving => "saveState saving",
                SaveState::Saved => "saveState saved",
                SaveState::Error => "saveState error",
            }>
                {move || match state.save.get() {
                    SaveState::Saving => state.tr("Сохранение…").into_any(),
                    SaveState::Error => state.tr("Не сохранено").into_any(),
                    SaveState::Saved => {
                        view! { <Icon name="check" size=13 /> " " {state.tr("Сохранено")} }.into_any()
                    }
                }}
            </span>
            <button
                type="button"
                class="tbBtn"
                title=move || state.tr("Свернуть")
                on:click=move |_| bridge::win_minimize()
            >
                <Icon name="minus" size=15 />
            </button>
            <button
                type="button"
                class="tbBtn"
                title=move || if state.win_max.get() { state.tr("Восстановить") } else { state.tr("Развернуть") }
                on:click=move |_| toggle_max()
            >
                {move || {
                    let name = if state.win_max.get() { "copy" } else { "square" };
                    view! { <Icon name=name size=13 /> }
                }}
            </button>
            <button
                type="button"
                class="tbBtn close"
                title=move || state.tr("Закрыть")
                on:click=move |_| bridge::win_close()
            >
                <Icon name="x" size=15 />
            </button>
        </header>
    }
    .into_any()
}

fn sidebar(state: AppState) -> AnyView {
    let groups = move || {
        let query = state.query.get().trim().to_lowercase();
        let lang = state.lang.get();
        let mut rendered: Vec<AnyView> = Vec::new();
        for (group_key, items) in NAV {
            let visible: Vec<&NavItem> = items
                .iter()
                .filter(|item| {
                    if query.is_empty() {
                        return true;
                    }
                    let label = translate(lang, item.label).to_lowercase();
                    let group = translate(lang, group_key).to_lowercase();
                    format!("{label} {} {group}", item.label.to_lowercase()).contains(&query)
                        || item.keywords.to_lowercase().contains(&query)
                })
                .collect();
            if visible.is_empty() {
                continue;
            }
            let buttons = visible
                .into_iter()
                .map(|item| {
                    let id = item.id;
                    let label = translate(lang, item.label);
                    view! {
                        <button
                            type="button"
                            class=move || {
                                if state.section.get() == id { "navItem active" } else { "navItem" }
                            }
                            aria-current=move || if state.section.get() == id { "page" } else { "false" }
                            title=label.clone()
                            on:click=move |_| state.section.set(id)
                        >
                            <Icon name=item.icon />
                            <span class="navText">{label.clone()}</span>
                        </button>
                    }
                })
                .collect_view();
            rendered.push(
                view! {
                    <div class="navGroup">
                        <span class="navLabel">{translate(lang, group_key)}</span>
                        {buttons}
                    </div>
                }
                .into_any(),
            );
        }
        rendered
    };
    let search_clear = move || {
        if state.query.get().is_empty() {
            None
        } else {
            Some(view! {
                <button type="button" title=state.tr("Очистить") on:click=move |_| state.query.set(String::new())>
                    <Icon name="x" size=13 />
                </button>
            })
        }
    };
    let empty_hint = move || {
        let has_groups = {
            let query = state.query.get().trim().to_lowercase();
            let lang = state.lang.get();
            NAV.iter().any(|(group_key, items)| {
                items.iter().any(|item| {
                    query.is_empty()
                        || translate(lang, item.label).to_lowercase().contains(&query)
                        || item.label.to_lowercase().contains(&query)
                        || format!(
                            "{} {}",
                            translate(lang, group_key).to_lowercase(),
                            item.keywords.to_lowercase()
                        )
                        .contains(&query)
                })
            })
        };
        (!has_groups).then(|| {
            view! {
                <p class="navEmpty">
                    {state.tr("Ничего не найдено. Попробуйте «звук», «тема», «обои» или «сброс».")}
                </p>
            }
        })
    };
    view! {
        <label class="search">
            <Icon name="search" size=15 />
            <input
                prop:value=move || state.query.get()
                on:input=move |event| state.query.set(event_target_value(&event))
                on:keydown=move |event: web_sys::KeyboardEvent| {
                    if event.key() == "Escape" {
                        state.query.set(String::new());
                    } else if event.key() == "Enter" {
                        let query = state.query.get_untracked().trim().to_lowercase();
                        if query.is_empty() {
                            return;
                        }
                        let lang = state.lang.get_untracked();
                        'outer: for (_, items) in NAV {
                            for item in items {
                                if translate(lang, item.label).to_lowercase().contains(&query)
                                    || item.label.to_lowercase().contains(&query)
                                    || item.keywords.to_lowercase().contains(&query)
                                {
                                    state.section.set(item.id);
                                    break 'outer;
                                }
                            }
                        }
                    }
                }
                placeholder=move || state.tr("Поиск по настройкам")
                spellcheck="false"
            />
            {move || search_clear()}
        </label>
        {move || groups().into_iter().collect_view()}
        {move || empty_hint()}
        <div class="sidebarFoot">
            <div class="avatar">"R"</div>
            <div>
                <b>"ruston"</b>
                <span>"RustonOS · alpha"</span>
            </div>
        </div>
    }
    .into_any()
}
