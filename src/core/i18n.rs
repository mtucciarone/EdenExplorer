use fluent_bundle::{FluentBundle, FluentResource};
use rust_embed::RustEmbed;
use std::borrow::Cow;
use std::collections::HashMap;
use unic_langid::LanguageIdentifier;

#[derive(RustEmbed)]
#[folder = "locales/"]
struct Localizations;

const FALLBACK_LOCALE: &str = "en-US";

pub struct I18n {
    current_locale: String,
    bundles: HashMap<String, FluentBundle<FluentResource>>,
}

impl I18n {
    pub fn new(default_locale: &str) -> Self {
        let mut bundles = HashMap::new();

        Self::load_locale(&mut bundles, FALLBACK_LOCALE);
        Self::load_locale(&mut bundles, default_locale);

        Self {
            current_locale: default_locale.to_string(),
            bundles,
        }
    }

    fn load_locale(bundles: &mut HashMap<String, FluentBundle<FluentResource>>, locale: &str) {
        if locale.is_empty() {
            return;
        }

        if bundles.contains_key(locale) {
            return;
        }

        let path = format!("{}/main.ftl", locale);

        let file = match Localizations::get(&path) {
            Some(f) => f,
            None => {
                eprintln!("Missing locale file: {}", path);
                return;
            }
        };

        let source = match file.data {
            Cow::Borrowed(bytes) => std::str::from_utf8(bytes).unwrap().to_string(),
            Cow::Owned(bytes) => String::from_utf8(bytes).unwrap(),
        };

        let resource = match FluentResource::try_new(source) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("Failed to parse Fluent resource for {}: {:?}", locale, e);
                return;
            }
        };

        let langid: LanguageIdentifier = match locale.parse() {
            Ok(id) => id,
            Err(e) => {
                eprintln!("Invalid language identifier '{}': {:?}", locale, e);
                return;
            }
        };

        let mut bundle = FluentBundle::new(vec![langid]);

        if let Err(e) = bundle.add_resource(resource) {
            eprintln!("Failed to add Fluent resource for {}: {:?}", locale, e);
            return;
        }

        bundles.insert(locale.to_string(), bundle);
    }

    pub fn set_locale(&mut self, locale: &str) {
        if locale.is_empty() {
            return;
        }

        Self::load_locale(&mut self.bundles, locale);

        if self.bundles.contains_key(locale) {
            self.current_locale = locale.to_string();
        }
    }

    pub fn tr(&self, key: &str) -> String {
        self.lookup(&self.current_locale, key)
            .or_else(|| self.lookup(FALLBACK_LOCALE, key))
            .unwrap_or_else(|| key.to_string())
    }

    fn lookup(&self, locale: &str, key: &str) -> Option<String> {
        let bundle = self.bundles.get(locale)?;
        let message = bundle.get_message(key)?;
        let pattern = message.value()?;

        let mut errors = vec![];

        Some(
            bundle
                .format_pattern(pattern, None, &mut errors)
                .to_string(),
        )
    }
}

#[cfg(test)]
#[path = "../../tests/unit/i18n.rs"]
mod tests;
