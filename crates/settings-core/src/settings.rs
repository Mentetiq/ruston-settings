//! Схема настроек (`Settings`), значения по умолчанию и валидирующий
//! `sanitize`: любые входные данные (старый файл, импортированный JSON,
//! `localStorage`) превращаются в корректные настройки без паник.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::regions::{CITIES, COUNTRIES, LANGUAGES};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UiLang {
    #[serde(rename = "ru")]
    #[default]
    Ru,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "pl")]
    Pl,
    #[serde(rename = "tr")]
    Tr,
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "ja-JP")]
    JaJp,
    #[serde(rename = "ar")]
    Ar,
}

impl UiLang {
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Ru => "ru",
            Self::En => "en",
            Self::De => "de",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::PtBr => "pt-BR",
            Self::Pl => "pl",
            Self::Tr => "tr",
            Self::ZhCn => "zh-CN",
            Self::JaJp => "ja-JP",
            Self::Ar => "ar",
        }
    }

    #[must_use]
    pub fn intl(self) -> &'static str {
        crate::regions::language_info(self.code()).intl
    }

    #[must_use]
    pub fn native(self) -> &'static str {
        crate::regions::language_info(self.code()).native
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FontFamily {
    #[default]
    System,
    Serif,
    Mono,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LetterSpacing {
    Tight,
    #[default]
    Normal,
    Wide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DoubleClickTitle {
    #[default]
    Maximize,
    Minimize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ClockFormat {
    #[default]
    #[serde(rename = "24h")]
    H24,
    #[serde(rename = "12h")]
    H12,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FirstDay {
    #[default]
    Mon,
    Sun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DateFormat {
    #[default]
    Dmy,
    #[serde(rename = "dmyShort")]
    DmyShort,
    #[serde(rename = "ymd")]
    Ymd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PanelClock {
    #[default]
    Datetime,
    Time,
    Date,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct RegionSettings {
    pub country: String,
    pub city: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppearanceSettings {
    pub theme: Theme,
    pub accent: u8,
    pub wallpaper: u8,
    pub custom_wallpaper: bool,
    pub live_wallpaper: bool,
    pub icon_size: i32,
    pub reduce_motion: bool,
    pub font_family: FontFamily,
    pub custom_font_name: String,
    pub font_scale: i32,
    pub letter_spacing: LetterSpacing,
    pub glass: bool,
    pub compact: bool,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            accent: 0,
            wallpaper: 0,
            custom_wallpaper: false,
            live_wallpaper: true,
            icon_size: 48,
            reduce_motion: false,
            font_family: FontFamily::System,
            custom_font_name: String::new(),
            font_scale: 100,
            letter_spacing: LetterSpacing::Normal,
            glass: true,
            compact: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DesktopSettings {
    pub workspaces: i32,
    pub show_shortcuts: bool,
    pub double_click_title: DoubleClickTitle,
    pub remember_windows: bool,
    pub window_animations: bool,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            workspaces: 3,
            show_shortcuts: true,
            double_click_title: DoubleClickTitle::Maximize,
            remember_windows: false,
            window_animations: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SoundSettings {
    pub volume: i32,
    pub muted: bool,
    pub ui_sounds: bool,
    pub ui_volume: i32,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            volume: 65,
            muted: false,
            ui_sounds: true,
            ui_volume: 70,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DisplaySettings {
    pub brightness: i32,
    pub night_light: bool,
    pub night_warmth: i32,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            brightness: 100,
            night_light: false,
            night_warmth: 16,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NotificationSettings {
    pub toasts: bool,
    pub sound: bool,
    pub dnd: bool,
    pub history_limit: i32,
    pub toast_duration: i32,
    pub badge: bool,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            toasts: true,
            sound: true,
            dnd: false,
            history_limit: 50,
            toast_duration: 4,
            badge: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DateTimeSettings {
    pub format: ClockFormat,
    pub seconds: bool,
    pub first_day: FirstDay,
    pub date_format: DateFormat,
    pub panel_clock: PanelClock,
    pub ntp: bool,
}

impl Default for DateTimeSettings {
    fn default() -> Self {
        Self {
            format: ClockFormat::H24,
            seconds: false,
            first_day: FirstDay::Mon,
            date_format: DateFormat::Dmy,
            panel_clock: PanelClock::Datetime,
            ntp: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PrivacySettings {
    pub clipboard_history: bool,
    pub clipboard_limit: i32,
    pub clear_clipboard_on_exit: bool,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            clipboard_history: true,
            clipboard_limit: 80,
            clear_clipboard_on_exit: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppsSettings {
    pub disabled: Vec<String>,
    pub removed: Vec<String>,
    pub autostart: Vec<String>,
    pub minimize_on_autostart: bool,
}

impl Default for AppsSettings {
    fn default() -> Self {
        Self {
            disabled: Vec::new(),
            removed: Vec::new(),
            autostart: vec!["ai".to_owned()],
            minimize_on_autostart: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub version: u32,
    pub language: UiLang,
    pub region: RegionSettings,
    pub appearance: AppearanceSettings,
    pub desktop: DesktopSettings,
    pub sound: SoundSettings,
    pub display: DisplaySettings,
    pub notifications: NotificationSettings,
    pub date_time: DateTimeSettings,
    pub privacy: PrivacySettings,
    pub apps: AppsSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            language: UiLang::default(),
            region: RegionSettings::default(),
            appearance: AppearanceSettings::default(),
            desktop: DesktopSettings::default(),
            sound: SoundSettings::default(),
            display: DisplaySettings::default(),
            notifications: NotificationSettings::default(),
            date_time: DateTimeSettings::default(),
            privacy: PrivacySettings::default(),
            apps: AppsSettings::default(),
        }
    }
}

fn bool_of(map: Option<&Map<String, Value>>, key: &str, fallback: bool) -> bool {
    map.and_then(|m| m.get(key))
        .and_then(Value::as_bool)
        .unwrap_or(fallback)
}

fn num_of(map: Option<&Map<String, Value>>, key: &str, fallback: i32, min: i32, max: i32) -> i32 {
    map.and_then(|m| m.get(key))
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite())
        .map_or(fallback, |v| {
            (v.round() as i64).clamp(i64::from(min), i64::from(max)) as i32
        })
}

fn enum_of<T: DeserializeOwned + Default>(map: Option<&Map<String, Value>>, key: &str) -> T {
    map.and_then(|m| m.get(key))
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default()
}

fn pick_i32(map: Option<&Map<String, Value>>, key: &str, allowed: &[i32], fallback: i32) -> i32 {
    map.and_then(|m| m.get(key))
        .and_then(Value::as_f64)
        .map(|v| v.round() as i64)
        .and_then(|v| i32::try_from(v).ok())
        .filter(|v| allowed.contains(v))
        .unwrap_or(fallback)
}

fn text_of(map: Option<&Map<String, Value>>, key: &str) -> String {
    map.and_then(|m| m.get(key))
        .and_then(Value::as_str)
        .map(|s| s.chars().take(160).collect())
        .unwrap_or_default()
}

fn list_of(map: Option<&Map<String, Value>>, key: &str, fallback: &[String]) -> Vec<String> {
    let Some(items) = map.and_then(|m| m.get(key)).and_then(Value::as_array) else {
        return fallback.to_vec();
    };
    let mut out: Vec<String> = Vec::new();
    for item in items {
        if let Some(s) = item.as_str() {
            if !out.iter().any(|existing| existing == s) {
                out.push(s.to_owned());
            }
        }
    }
    out
}

/// Приводит произвольный JSON к валидным настройкам: неизвестные поля
/// отбрасываются, числа зажимаются, перечисления проверяются по списку.
#[must_use]
pub fn sanitize(raw: &Value) -> Settings {
    let default = Settings::default();
    let Some(root) = raw.as_object() else {
        return default;
    };
    let sec = |key: &str| root.get(key).and_then(Value::as_object);

    let a = sec("appearance");
    let desk = sec("desktop");
    let snd = sec("sound");
    let dsp = sec("display");
    let ntf = sec("notifications");
    let dt = sec("dateTime");
    let prv = sec("privacy");
    let apps = sec("apps");
    let reg = sec("region");

    let da = AppearanceSettings::default();
    let dd = DesktopSettings::default();
    let ds = SoundSettings::default();
    let ddisp = DisplaySettings::default();
    let dn = NotificationSettings::default();
    let ddt = DateTimeSettings::default();
    let dp = PrivacySettings::default();
    let dapps = AppsSettings::default();

    let country = reg
        .and_then(|m| m.get("country"))
        .and_then(Value::as_str)
        .filter(|code| COUNTRIES.iter().any(|c| c.code == *code))
        .unwrap_or_default()
        .to_owned();
    let city = reg
        .and_then(|m| m.get("city"))
        .and_then(Value::as_str)
        .filter(|id| CITIES.iter().any(|c| c.id == *id && c.country == country))
        .unwrap_or_default()
        .to_owned();

    let language = root
        .get("language")
        .and_then(|v| serde_json::from_value::<UiLang>(v.clone()).ok())
        .unwrap_or_default();
    debug_assert!(LANGUAGES.iter().any(|l| l.code == language.code()));

    Settings {
        version: 1,
        language,
        region: RegionSettings { country, city },
        appearance: AppearanceSettings {
            theme: enum_of(a, "theme"),
            accent: num_of(a, "accent", i32::from(da.accent), 0, 2) as u8,
            wallpaper: num_of(a, "wallpaper", i32::from(da.wallpaper), 0, 2) as u8,
            custom_wallpaper: bool_of(a, "customWallpaper", da.custom_wallpaper),
            live_wallpaper: bool_of(a, "liveWallpaper", da.live_wallpaper),
            icon_size: num_of(a, "iconSize", da.icon_size, 36, 60),
            reduce_motion: bool_of(a, "reduceMotion", da.reduce_motion),
            font_family: enum_of(a, "fontFamily"),
            custom_font_name: text_of(a, "customFontName"),
            font_scale: num_of(a, "fontScale", da.font_scale, 90, 120),
            letter_spacing: enum_of(a, "letterSpacing"),
            glass: bool_of(a, "glass", da.glass),
            compact: bool_of(a, "compact", da.compact),
        },
        desktop: DesktopSettings {
            workspaces: num_of(desk, "workspaces", dd.workspaces, 1, 6),
            show_shortcuts: bool_of(desk, "showShortcuts", dd.show_shortcuts),
            double_click_title: enum_of(desk, "doubleClickTitle"),
            remember_windows: bool_of(desk, "rememberWindows", dd.remember_windows),
            window_animations: bool_of(desk, "windowAnimations", dd.window_animations),
        },
        sound: SoundSettings {
            volume: num_of(snd, "volume", ds.volume, 0, 100),
            muted: bool_of(snd, "muted", ds.muted),
            ui_sounds: bool_of(snd, "uiSounds", ds.ui_sounds),
            ui_volume: num_of(snd, "uiVolume", ds.ui_volume, 0, 100),
        },
        display: DisplaySettings {
            brightness: num_of(dsp, "brightness", ddisp.brightness, 20, 100),
            night_light: bool_of(dsp, "nightLight", ddisp.night_light),
            night_warmth: num_of(dsp, "nightWarmth", ddisp.night_warmth, 10, 40),
        },
        notifications: NotificationSettings {
            toasts: bool_of(ntf, "toasts", dn.toasts),
            sound: bool_of(ntf, "sound", dn.sound),
            dnd: bool_of(ntf, "dnd", dn.dnd),
            history_limit: pick_i32(ntf, "historyLimit", &[10, 50, 100], dn.history_limit),
            toast_duration: pick_i32(ntf, "toastDuration", &[2, 4, 6], dn.toast_duration),
            badge: bool_of(ntf, "badge", dn.badge),
        },
        date_time: DateTimeSettings {
            format: enum_of(dt, "format"),
            seconds: bool_of(dt, "seconds", ddt.seconds),
            first_day: enum_of(dt, "firstDay"),
            date_format: enum_of(dt, "dateFormat"),
            panel_clock: enum_of(dt, "panelClock"),
            ntp: bool_of(dt, "ntp", ddt.ntp),
        },
        privacy: PrivacySettings {
            clipboard_history: bool_of(prv, "clipboardHistory", dp.clipboard_history),
            clipboard_limit: pick_i32(prv, "clipboardLimit", &[20, 40, 80], dp.clipboard_limit),
            clear_clipboard_on_exit: bool_of(
                prv,
                "clearClipboardOnExit",
                dp.clear_clipboard_on_exit,
            ),
        },
        apps: AppsSettings {
            disabled: list_of(apps, "disabled", &dapps.disabled),
            removed: list_of(apps, "removed", &dapps.removed),
            autostart: list_of(apps, "autostart", &dapps.autostart),
            minimize_on_autostart: bool_of(
                apps,
                "minimizeOnAutostart",
                dapps.minimize_on_autostart,
            ),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn defaults_match_product_spec() {
        let d = Settings::default();
        assert_eq!(d.version, 1);
        assert_eq!(d.language, UiLang::Ru);
        assert_eq!(d.appearance.theme, Theme::Dark);
        assert!(d.appearance.live_wallpaper);
        assert_eq!(d.appearance.font_scale, 100);
        assert_eq!(d.sound.volume, 65);
        assert_eq!(d.display.brightness, 100);
        assert_eq!(d.apps.autostart, vec!["ai".to_owned()]);
        assert!(d.apps.disabled.is_empty());
        assert_eq!(d.date_time.format, ClockFormat::H24);
        assert_eq!(d.privacy.clipboard_limit, 80);
    }

    #[test]
    fn sanitize_of_garbage_returns_defaults() {
        assert_eq!(sanitize(&json!(null)), Settings::default());
        assert_eq!(sanitize(&json!("text")), Settings::default());
        assert_eq!(sanitize(&json!([1, 2, 3])), Settings::default());
        assert_eq!(sanitize(&json!({})), Settings::default());
    }

    #[test]
    fn old_settings_without_new_sections_get_defaults() {
        // Файл первой версии (до шрифтов, региона и приложений).
        let old = json!({
            "version": 1,
            "appearance": { "theme": "light", "accent": 2, "liveWallpaper": false, "iconSize": 54 }
        });
        let s = sanitize(&old);
        assert_eq!(s.appearance.theme, Theme::Light);
        assert_eq!(s.appearance.accent, 2);
        assert!(!s.appearance.live_wallpaper);
        assert_eq!(s.appearance.icon_size, 54);
        assert_eq!(s.appearance.font_family, FontFamily::System);
        assert_eq!(s.apps.autostart, vec!["ai".to_owned()]);
        assert_eq!(s.language, UiLang::Ru);
        assert!(s.region.country.is_empty());
    }

    #[test]
    fn numbers_are_clamped_and_bad_enums_fall_back() {
        let raw = json!({
            "language": "xx",
            "appearance": {
                "theme": "neon", "accent": 9, "wallpaper": -3, "iconSize": 999,
                "fontScale": 10, "fontFamily": "comic", "letterSpacing": "mega",
                "customFontName": 42
            },
            "sound": { "volume": -10, "uiVolume": 300 },
            "display": { "brightness": 1, "nightWarmth": 99 },
            "notifications": { "historyLimit": 77, "toastDuration": 9, "badge": "yes" },
            "privacy": { "clipboardLimit": 50 },
            "desktop": { "workspaces": 100 }
        });
        let s = sanitize(&raw);
        assert_eq!(s.language, UiLang::Ru);
        assert_eq!(s.appearance.theme, Theme::Dark);
        assert_eq!(s.appearance.accent, 2);
        assert_eq!(s.appearance.wallpaper, 0);
        assert_eq!(s.appearance.icon_size, 60);
        assert_eq!(s.appearance.font_scale, 90);
        assert_eq!(s.appearance.font_family, FontFamily::System);
        assert_eq!(s.appearance.letter_spacing, LetterSpacing::Normal);
        assert_eq!(s.appearance.custom_font_name, "");
        assert_eq!(s.sound.volume, 0);
        assert_eq!(s.sound.ui_volume, 100);
        assert_eq!(s.display.brightness, 20);
        assert_eq!(s.display.night_warmth, 40);
        assert_eq!(s.notifications.history_limit, 50);
        assert_eq!(s.notifications.toast_duration, 4);
        assert!(s.notifications.badge);
        assert_eq!(s.privacy.clipboard_limit, 80);
        assert_eq!(s.desktop.workspaces, 6);
    }

    #[test]
    fn region_city_must_belong_to_country_and_be_known() {
        let ok = sanitize(&json!({ "region": { "country": "JP", "city": "Asia/Tokyo" } }));
        assert_eq!(ok.region.country, "JP");
        assert_eq!(ok.region.city, "Asia/Tokyo");

        // Токио не в России — город сбрасывается, страна остаётся.
        let mismatch = sanitize(&json!({ "region": { "country": "RU", "city": "Asia/Tokyo" } }));
        assert_eq!(mismatch.region.country, "RU");
        assert_eq!(mismatch.region.city, "");

        // Неизвестная страна и пояс — системный.
        let bad = sanitize(&json!({ "region": { "country": "XX", "city": "Not/AZone" } }));
        assert_eq!(bad.region.country, "");
        assert_eq!(bad.region.city, "");
    }

    #[test]
    fn lists_keep_only_strings_and_dedupe() {
        let s = sanitize(&json!({
            "apps": { "disabled": ["music", 5, "music", "notes"], "autostart": "nope" }
        }));
        assert_eq!(
            s.apps.disabled,
            vec!["music".to_owned(), "notes".to_owned()]
        );
        // Не массив — значит значение по умолчанию.
        assert_eq!(s.apps.autostart, vec!["ai".to_owned()]);
        let empty = sanitize(&json!({ "apps": { "autostart": [] } }));
        assert!(empty.apps.autostart.is_empty());
    }

    #[test]
    fn serialize_deserialize_roundtrip_keeps_schema_keys() {
        let s = sanitize(&json!({
            "language": "en",
            "region": { "country": "JP", "city": "Asia/Tokyo" },
            "appearance": { "theme": "auto", "fontFamily": "custom", "customFontName": "Inter.ttf", "compact": true },
            "dateTime": { "format": "12h", "dateFormat": "ymd", "panelClock": "time", "seconds": true },
            "apps": { "removed": ["music"], "minimizeOnAutostart": true }
        }));
        let value = serde_json::to_value(&s).expect("serialize");
        assert_eq!(value["appearance"]["customFontName"], "Inter.ttf");
        assert_eq!(value["appearance"]["fontScale"], 100);
        assert_eq!(value["dateTime"]["format"], "12h");
        assert_eq!(value["apps"]["removed"][0], "music");
        let again = sanitize(&value);
        assert_eq!(s, again);
    }
}
