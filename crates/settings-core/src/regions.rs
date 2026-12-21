//! Страны, города, языки и работа с часовыми поясами.
//!
//! Список городов совпадает с курируемым списком Rust Clock
//! (`RustonOS/crates/clock-app/src/timezone.rs`), а формат ключа настроек —
//! `rustonos.clock.settings.v1` (`{"schema":1,"zone":"Europe/Moscow"}`).

use chrono::{Datelike, Offset, TimeZone, Timelike, Utc, Weekday};
use chrono_tz::Tz;

use crate::settings::UiLang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Country {
    pub code: &'static str,
    pub ru: &'static str,
    pub en: &'static str,
}

pub const COUNTRIES: &[Country] = &[
    Country {
        code: "AU",
        ru: "Австралия",
        en: "Australia",
    },
    Country {
        code: "AR",
        ru: "Аргентина",
        en: "Argentina",
    },
    Country {
        code: "AE",
        ru: "ОАЭ",
        en: "United Arab Emirates",
    },
    Country {
        code: "BR",
        ru: "Бразилия",
        en: "Brazil",
    },
    Country {
        code: "GB",
        ru: "Великобритания",
        en: "United Kingdom",
    },
    Country {
        code: "DE",
        ru: "Германия",
        en: "Germany",
    },
    Country {
        code: "EG",
        ru: "Египет",
        en: "Egypt",
    },
    Country {
        code: "IN",
        ru: "Индия",
        en: "India",
    },
    Country {
        code: "ES",
        ru: "Испания",
        en: "Spain",
    },
    Country {
        code: "CA",
        ru: "Канада",
        en: "Canada",
    },
    Country {
        code: "KE",
        ru: "Кения",
        en: "Kenya",
    },
    Country {
        code: "CN",
        ru: "Китай",
        en: "China",
    },
    Country {
        code: "KI",
        ru: "Кирибати",
        en: "Kiribati",
    },
    Country {
        code: "MX",
        ru: "Мексика",
        en: "Mexico",
    },
    Country {
        code: "NP",
        ru: "Непал",
        en: "Nepal",
    },
    Country {
        code: "NG",
        ru: "Нигерия",
        en: "Nigeria",
    },
    Country {
        code: "NZ",
        ru: "Новая Зеландия",
        en: "New Zealand",
    },
    Country {
        code: "PL",
        ru: "Польша",
        en: "Poland",
    },
    Country {
        code: "PT",
        ru: "Португалия",
        en: "Portugal",
    },
    Country {
        code: "RU",
        ru: "Россия",
        en: "Russia",
    },
    Country {
        code: "US",
        ru: "США",
        en: "United States",
    },
    Country {
        code: "TH",
        ru: "Таиланд",
        en: "Thailand",
    },
    Country {
        code: "TR",
        ru: "Турция",
        en: "Türkiye",
    },
    Country {
        code: "FR",
        ru: "Франция",
        en: "France",
    },
    Country {
        code: "ZA",
        ru: "ЮАР",
        en: "South Africa",
    },
    Country {
        code: "JP",
        ru: "Япония",
        en: "Japan",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionCity {
    /// Канонический IANA id — он же значение в `rustonos.clock.settings.v1`.
    pub id: &'static str,
    pub city: &'static str,
    pub country: &'static str,
}

pub const CITIES: &[RegionCity] = &[
    RegionCity {
        id: "Pacific/Honolulu",
        city: "Honolulu",
        country: "US",
    },
    RegionCity {
        id: "America/Los_Angeles",
        city: "Los Angeles",
        country: "US",
    },
    RegionCity {
        id: "America/Denver",
        city: "Denver",
        country: "US",
    },
    RegionCity {
        id: "America/Mexico_City",
        city: "Mexico City",
        country: "MX",
    },
    RegionCity {
        id: "America/Chicago",
        city: "Chicago",
        country: "US",
    },
    RegionCity {
        id: "America/New_York",
        city: "New York",
        country: "US",
    },
    RegionCity {
        id: "America/Toronto",
        city: "Toronto",
        country: "CA",
    },
    RegionCity {
        id: "America/St_Johns",
        city: "St. John's",
        country: "CA",
    },
    RegionCity {
        id: "America/Sao_Paulo",
        city: "São Paulo",
        country: "BR",
    },
    RegionCity {
        id: "America/Argentina/Buenos_Aires",
        city: "Buenos Aires",
        country: "AR",
    },
    RegionCity {
        id: "Europe/Lisbon",
        city: "Lisbon",
        country: "PT",
    },
    RegionCity {
        id: "Europe/London",
        city: "London",
        country: "GB",
    },
    RegionCity {
        id: "Europe/Paris",
        city: "Paris",
        country: "FR",
    },
    RegionCity {
        id: "Europe/Berlin",
        city: "Berlin",
        country: "DE",
    },
    RegionCity {
        id: "Europe/Madrid",
        city: "Madrid",
        country: "ES",
    },
    RegionCity {
        id: "Europe/Warsaw",
        city: "Warsaw",
        country: "PL",
    },
    RegionCity {
        id: "Africa/Lagos",
        city: "Lagos",
        country: "NG",
    },
    RegionCity {
        id: "Africa/Cairo",
        city: "Cairo",
        country: "EG",
    },
    RegionCity {
        id: "Africa/Johannesburg",
        city: "Johannesburg",
        country: "ZA",
    },
    RegionCity {
        id: "Africa/Nairobi",
        city: "Nairobi",
        country: "KE",
    },
    RegionCity {
        id: "Europe/Istanbul",
        city: "Istanbul",
        country: "TR",
    },
    RegionCity {
        id: "Europe/Moscow",
        city: "Moscow",
        country: "RU",
    },
    RegionCity {
        id: "Asia/Dubai",
        city: "Dubai",
        country: "AE",
    },
    RegionCity {
        id: "Asia/Kolkata",
        city: "New Delhi",
        country: "IN",
    },
    RegionCity {
        id: "Asia/Kathmandu",
        city: "Kathmandu",
        country: "NP",
    },
    RegionCity {
        id: "Asia/Bangkok",
        city: "Bangkok",
        country: "TH",
    },
    RegionCity {
        id: "Asia/Shanghai",
        city: "Shanghai",
        country: "CN",
    },
    RegionCity {
        id: "Asia/Tokyo",
        city: "Tokyo",
        country: "JP",
    },
    RegionCity {
        id: "Australia/Perth",
        city: "Perth",
        country: "AU",
    },
    RegionCity {
        id: "Australia/Adelaide",
        city: "Adelaide",
        country: "AU",
    },
    RegionCity {
        id: "Australia/Sydney",
        city: "Sydney",
        country: "AU",
    },
    RegionCity {
        id: "Asia/Vladivostok",
        city: "Vladivostok",
        country: "RU",
    },
    RegionCity {
        id: "Pacific/Auckland",
        city: "Auckland",
        country: "NZ",
    },
    RegionCity {
        id: "Pacific/Kiritimati",
        city: "Kiritimati",
        country: "KI",
    },
];

/// Язык интерфейса RustonOS: код, родное название и тег для Intl/сообщений.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageInfo {
    pub code: &'static str,
    pub native: &'static str,
    pub intl: &'static str,
}

pub const LANGUAGES: &[LanguageInfo] = &[
    LanguageInfo {
        code: "ru",
        native: "Русский",
        intl: "ru-RU",
    },
    LanguageInfo {
        code: "en",
        native: "English",
        intl: "en-US",
    },
    LanguageInfo {
        code: "de",
        native: "Deutsch",
        intl: "de-DE",
    },
    LanguageInfo {
        code: "fr",
        native: "Français",
        intl: "fr-FR",
    },
    LanguageInfo {
        code: "es",
        native: "Español",
        intl: "es-ES",
    },
    LanguageInfo {
        code: "pt-BR",
        native: "Português (Brasil)",
        intl: "pt-BR",
    },
    LanguageInfo {
        code: "pl",
        native: "Polski",
        intl: "pl-PL",
    },
    LanguageInfo {
        code: "tr",
        native: "Türkçe",
        intl: "tr-TR",
    },
    LanguageInfo {
        code: "zh-CN",
        native: "简体中文",
        intl: "zh-CN",
    },
    LanguageInfo {
        code: "ja-JP",
        native: "日本語",
        intl: "ja-JP",
    },
    LanguageInfo {
        code: "ar",
        native: "العربية",
        intl: "ar-SA",
    },
];

#[must_use]
pub fn country(code: &str) -> Option<&'static Country> {
    COUNTRIES.iter().find(|c| c.code == code)
}

#[must_use]
pub fn country_name(code: &str, lang: UiLang) -> &str {
    country(code).map_or(code, |c| if lang == UiLang::Ru { c.ru } else { c.en })
}

#[must_use]
pub fn cities_of(country_code: &str) -> Vec<&'static RegionCity> {
    CITIES
        .iter()
        .filter(|c| c.country == country_code)
        .collect()
}

#[must_use]
pub fn city_by_id(id: &str) -> Option<&'static RegionCity> {
    CITIES.iter().find(|c| c.id == id)
}

#[must_use]
pub fn language_info(code: &str) -> LanguageInfo {
    LANGUAGES
        .iter()
        .copied()
        .find(|l| l.code == code)
        .unwrap_or(LANGUAGES[0])
}

/// Локальные дата и время в выбранном поясе (или в системном).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateParts {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub weekday: Weekday,
}

/// `system_offset_min` — смещение системного пояса в минутах от UTC
/// (например, Москва: +180). Используется, когда `zone` не задан или невалиден.
#[must_use]
pub fn date_parts(zone: Option<&str>, utc_ms: i64, system_offset_min: i32) -> DateParts {
    if let Some(tz) = zone.and_then(|z| z.parse::<Tz>().ok()) {
        if let Some(utc) = Utc.timestamp_millis_opt(utc_ms).single() {
            let local = utc.with_timezone(&tz);
            return DateParts {
                year: local.year(),
                month: local.month(),
                day: local.day(),
                hour: local.hour(),
                minute: local.minute(),
                second: local.second(),
                weekday: local.weekday(),
            };
        }
    }
    let shifted = utc_ms.saturating_add(i64::from(system_offset_min) * 60_000);
    let Some(local) = Utc.timestamp_millis_opt(shifted).single() else {
        return DateParts {
            year: 1970,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
            weekday: Weekday::Thu,
        };
    };
    DateParts {
        year: local.year(),
        month: local.month(),
        day: local.day(),
        hour: local.hour(),
        minute: local.minute(),
        second: local.second(),
        weekday: local.weekday(),
    }
}

/// Смещение пояса в минутах от UTC на данный момент (с учётом летнего времени).
fn offset_minutes(zone: Option<&str>, utc_ms: i64, system_offset_min: i32) -> i32 {
    if let Some(tz) = zone.and_then(|z| z.parse::<Tz>().ok()) {
        if let Some(utc) = Utc.timestamp_millis_opt(utc_ms).single() {
            return tz
                .offset_from_utc_datetime(&utc.naive_utc())
                .fix()
                .local_minus_utc()
                / 60;
        }
    }
    system_offset_min
}

/// `UTC+03:00`, `UTC+05:30`, `UTC-03:30`.
#[must_use]
pub fn offset_label(zone: Option<&str>, utc_ms: i64, system_offset_min: i32) -> String {
    let minutes = offset_minutes(zone, utc_ms, system_offset_min);
    let sign = if minutes < 0 { '-' } else { '+' };
    let abs = minutes.unsigned_abs();
    format!("UTC{sign}{:02}:{:02}", abs / 60, abs % 60)
}

/// Время в формате `ЧЧ:ММ` / `ЧЧ:ММ:СС` (24 ч) или `ЧЧ:ММ PM` (12 ч).
#[must_use]
pub fn format_time(parts: &DateParts, hour12: bool, seconds: bool) -> String {
    let (hour, suffix) = if hour12 {
        let h = parts.hour % 12;
        (
            if h == 0 { 12 } else { h },
            if parts.hour < 12 { " AM" } else { " PM" },
        )
    } else {
        (parts.hour, "")
    };
    if seconds {
        format!("{hour:02}:{:02}:{:02}{suffix}", parts.minute, parts.second)
    } else {
        format!("{hour:02}:{:02}{suffix}", parts.minute)
    }
}

const WEEKDAYS_RU: [&str; 7] = [
    "понедельник",
    "вторник",
    "среда",
    "четверг",
    "пятница",
    "суббота",
    "воскресенье",
];
const WEEKDAYS_EN: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const MONTHS_RU: [&str; 12] = [
    "января",
    "февраля",
    "марта",
    "апреля",
    "мая",
    "июня",
    "июля",
    "августа",
    "сентября",
    "октября",
    "ноября",
    "декабря",
];
const MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn weekday_index(day: Weekday) -> usize {
    day.num_days_from_monday() as usize
}

/// «понедельник, 21 декабря» / «Monday, December 21».
#[must_use]
pub fn format_long_date(parts: &DateParts, lang: UiLang) -> String {
    let wd = weekday_index(parts.weekday);
    let month = (parts.month.clamp(1, 12) - 1) as usize;
    if lang == UiLang::Ru {
        format!("{}, {} {}", WEEKDAYS_RU[wd], parts.day, MONTHS_RU[month])
    } else {
        format!("{}, {} {}", WEEKDAYS_EN[wd], MONTHS_EN[month], parts.day)
    }
}

/// `21.12.2026`, `21.12` или `2026-12-21`.
#[must_use]
pub fn format_numeric_date(parts: &DateParts, format: &str) -> String {
    match format {
        "dmyShort" => format!("{:02}.{:02}", parts.day, parts.month),
        "ymd" => format!("{:04}-{:02}-{:02}", parts.year, parts.month, parts.day),
        _ => format!("{:02}.{:02}.{:04}", parts.day, parts.month, parts.year),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12-21 12:00:00 UTC (понедельник).
    const T: i64 = 1_797_854_400_000;

    #[test]
    fn curated_cities_have_valid_unique_iana_ids_and_known_countries() {
        let mut ids = std::collections::BTreeSet::new();
        for entry in CITIES {
            assert!(ids.insert(entry.id), "дубликат пояса: {}", entry.id);
            assert!(
                entry.id.parse::<Tz>().is_ok(),
                "невалидный IANA id: {}",
                entry.id
            );
            assert!(
                country(entry.country).is_some(),
                "неизвестная страна: {}",
                entry.country
            );
            assert!(!cities_of(entry.country).is_empty());
        }
        assert_eq!(CITIES.len(), 34);
        assert_eq!(COUNTRIES.len(), 26);
    }

    #[test]
    fn offsets_cover_half_and_quarter_hour_zones() {
        assert_eq!(offset_label(Some("Europe/Moscow"), T, 0), "UTC+03:00");
        assert_eq!(offset_label(Some("Asia/Tokyo"), T, 0), "UTC+09:00");
        assert_eq!(offset_label(Some("Asia/Kolkata"), T, 0), "UTC+05:30");
        assert_eq!(offset_label(Some("Asia/Kathmandu"), T, 0), "UTC+05:45");
        assert_eq!(offset_label(Some("America/St_Johns"), T, 0), "UTC-03:30");
        assert_eq!(offset_label(Some("Pacific/Kiritimati"), T, 0), "UTC+14:00");
        assert_eq!(offset_label(Some("America/New_York"), T, 0), "UTC-05:00");
        // Летнее время Берлина: 15 июля 2026, 12:00 UTC → UTC+02:00.
        assert_eq!(
            offset_label(Some("Europe/Berlin"), 1_784_073_600_000, 0),
            "UTC+02:00"
        );
        // Невалидный пояс — системное смещение.
        assert_eq!(offset_label(Some("Not/AZone"), T, 180), "UTC+03:00");
        assert_eq!(offset_label(None, T, -300), "UTC-05:00");
    }

    #[test]
    fn parts_and_formatting_respect_zone_and_language() {
        let tokyo = date_parts(Some("Asia/Tokyo"), T, 0);
        assert_eq!((tokyo.hour, tokyo.minute, tokyo.day), (21, 0, 21));
        assert_eq!(format_time(&tokyo, false, true), "21:00:00");
        assert_eq!(format_time(&tokyo, false, false), "21:00");
        assert_eq!(format_time(&tokyo, true, false), "09:00 PM");

        let moscow = date_parts(Some("Europe/Moscow"), T, 0);
        assert_eq!((moscow.hour, moscow.minute), (15, 0));
        assert_eq!(
            format_long_date(&moscow, UiLang::Ru),
            "понедельник, 21 декабря"
        );
        assert_eq!(format_long_date(&moscow, UiLang::En), "Monday, December 21");

        // Системное смещение, когда пояс не выбран.
        let sys = date_parts(None, T, 180);
        assert_eq!((sys.hour, sys.minute), (15, 0));

        // Полночь в 12-часовом формате — 12 AM.
        let midnight = date_parts(Some("UTC"), T - 12 * 3_600_000, 0);
        assert_eq!(format_time(&midnight, true, false), "12:00 AM");
    }

    #[test]
    fn numeric_dates_match_formats() {
        let parts = DateParts {
            year: 2026,
            month: 12,
            day: 21,
            hour: 15,
            minute: 0,
            second: 0,
            weekday: Weekday::Mon,
        };
        assert_eq!(format_numeric_date(&parts, "dmy"), "21.12.2026");
        assert_eq!(format_numeric_date(&parts, "dmyShort"), "21.12");
        assert_eq!(format_numeric_date(&parts, "ymd"), "2026-12-21");
    }

    #[test]
    fn language_list_has_russian_and_english() {
        assert_eq!(language_info("ru").native, "Русский");
        assert_eq!(language_info("en").intl, "en-US");
        assert_eq!(language_info("unknown").code, "ru");
        assert_eq!(country_name("JP", UiLang::Ru), "Япония");
        assert_eq!(country_name("JP", UiLang::En), "Japan");
        assert_eq!(city_by_id("Asia/Tokyo").map(|c| c.city), Some("Tokyo"));
    }
}
