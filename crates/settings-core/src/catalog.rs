//! Каталог приложений для раздела «Приложения».
//!
//! Сейчас это примеры из прототипа (`catalog/apps.json`), которые заменяются
//! финальным списком без изменения кода.

use std::sync::LazyLock;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogApp {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub icon: String,
    pub gradient: String,
    pub can_disable: bool,
    pub can_remove: bool,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub logo: String,
    #[serde(default)]
    pub size: i64,
}

#[derive(Deserialize)]
struct CatalogFile {
    apps: Vec<CatalogApp>,
}

static APPS: LazyLock<Vec<CatalogApp>> = LazyLock::new(|| {
    serde_json::from_str::<CatalogFile>(include_str!("../../../catalog/apps.json"))
        .map(|file| file.apps)
        .unwrap_or_default()
});

#[must_use]
pub fn apps() -> &'static [CatalogApp] {
    &APPS
}

/// Ключ перевода для названия категории приложения.
#[must_use]
pub fn category_key(category: &str) -> &'static str {
    match category {
        "system" => "Системное",
        "standard" => "Стандартное",
        "rustyard" => "Rustyard",
        "user" => "Пользовательское",
        _ => "Стандартное",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads_sample_apps() {
        let list = apps();
        assert_eq!(list.len(), 74);
        let mut ids = std::collections::BTreeSet::new();
        for app in list {
            assert!(ids.insert(app.id.as_str()), "дубликат id: {}", app.id);
            assert!(!app.name.is_empty());
            assert!(matches!(
                app.category.as_str(),
                "system" | "standard" | "rustyard" | "user"
            ));
            assert!(app.gradient.contains(','));
            assert!(app.logo.starts_with("assets/logos/"), "логотип: {}", app.id);
            assert!(app.size >= 0, "размер: {}", app.id);
            if app.id != "welcome" {
                assert!(
                    app.url.starts_with("https://"),
                    "ссылка проекта: {}",
                    app.id
                );
            }
        }
    }

    #[test]
    fn settings_and_store_are_protected() {
        let settings = apps()
            .iter()
            .find(|a| a.id == "settings")
            .expect("settings");
        assert!(!settings.can_disable && !settings.can_remove);
        let clock = apps().iter().find(|a| a.id == "clock").expect("clock");
        assert!(!clock.can_disable && !clock.can_remove);
        let store = apps().iter().find(|a| a.id == "rustyard").expect("store");
        assert!(store.can_disable && !store.can_remove);
        let firefox = apps().iter().find(|a| a.id == "firefox").expect("firefox");
        assert!(firefox.can_disable && firefox.can_remove);
        assert!(apps().iter().any(|a| a.id == "wezterm"));
        assert!(apps().iter().any(|a| a.id == "rscode"));
        assert!(apps().iter().any(|a| a.id == "artcraft"));
    }

    #[test]
    fn category_keys_are_stable() {
        assert_eq!(category_key("system"), "Системное");
        assert_eq!(category_key("standard"), "Стандартное");
        assert_eq!(category_key("rustyard"), "Rustyard");
        assert_eq!(category_key("unknown"), "Стандартное");
    }
}
