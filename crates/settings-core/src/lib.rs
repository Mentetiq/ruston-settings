//! Ядро настроек RustonOS: схема и валидация (`Settings`), страны/города/часовые
//! пояса (совместимые с Clock), каталог приложений и переводы интерфейса.
//! Крейт без платформенных зависимостей — собирается и тестируется нативно.

pub mod catalog;
mod i18n_en;
pub mod regions;
pub mod settings;

pub use settings::*;

/// Перевод строки интерфейса. Русский — исходный язык (ключ = строка),
/// для остальных используется английский словарь (см. `i18n_en.rs`).
#[must_use]
pub fn translate(lang: UiLang, key: &str) -> String {
    if lang == UiLang::Ru {
        return key.to_owned();
    }
    i18n_en::en(key).unwrap_or(key).to_owned()
}

/// Перевод с подстановкой `{name}`-плейсхолдеров.
#[must_use]
pub fn translate_vars(lang: UiLang, key: &str, vars: &[(&str, &str)]) -> String {
    let mut out = translate(lang, key);
    for (name, value) in vars {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn russian_is_the_source_language() {
        assert_eq!(translate(UiLang::Ru, "Внешний вид"), "Внешний вид");
        assert_eq!(translate(UiLang::En, "Внешний вид"), "Appearance");
        // Неизвестный ключ не паникует и возвращается как есть.
        assert_eq!(
            translate(UiLang::En, "нет такого ключа"),
            "нет такого ключа"
        );
    }

    #[test]
    fn placeholders_are_replaced() {
        let text = translate_vars(UiLang::En, "Язык изменён: {lang}", &[("lang", "English")]);
        assert_eq!(text, "Language changed: English");
    }
}
