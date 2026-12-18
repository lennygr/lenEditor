//! Translations. Every UI string goes through [`I18n::tr`]; no text is hard-coded in the UI.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

/// Languages shipped in the binary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    It,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::It, Lang::En];

    pub fn code(self) -> &'static str {
        match self {
            Lang::It => "it",
            Lang::En => "en",
        }
    }

    /// Name of the language in itself (not translated).
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::It => "Italiano",
            Lang::En => "English",
        }
    }

    fn source(self) -> &'static str {
        match self {
            Lang::It => include_str!("../locales/it.ftl"),
            Lang::En => include_str!("../locales/en.ftl"),
        }
    }

    /// Picks a shipped language from a locale like `en-US`; Italian otherwise.
    pub fn from_locale(locale: &str) -> Lang {
        if locale.to_ascii_lowercase().starts_with("en") {
            Lang::En
        } else {
            Lang::It
        }
    }
}

pub struct I18n {
    lang: Lang,
    bundle: FluentBundle<FluentResource>,
    fallback: FluentBundle<FluentResource>,
}

fn bundle(lang: Lang) -> FluentBundle<FluentResource> {
    let id: LanguageIdentifier = lang.code().parse().expect("valid language id");
    let mut b = FluentBundle::new(vec![id]);
    b.set_use_isolating(false);
    let res = FluentResource::try_new(lang.source().to_owned()).expect("shipped .ftl parses");
    b.add_resource(res)
        .expect("no duplicate ids in shipped .ftl");
    b
}

impl I18n {
    pub fn new(lang: Lang) -> Self {
        Self {
            lang,
            bundle: bundle(lang),
            fallback: bundle(Lang::En),
        }
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    pub fn set_lang(&mut self, lang: Lang) {
        if lang != self.lang {
            *self = Self::new(lang);
        }
    }

    /// Translates `key`; falls back to English, then to the key itself.
    pub fn tr(&self, key: &str) -> String {
        self.tr_args(key, None)
    }

    pub fn tr_args(&self, key: &str, args: Option<&FluentArgs>) -> String {
        for b in [&self.bundle, &self.fallback] {
            if let Some(pattern) = b.get_message(key).and_then(|m| m.value()) {
                let mut errors = vec![];
                return b.format_pattern(pattern, args, &mut errors).into_owned();
            }
        }
        key.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(src: &str) -> Vec<&str> {
        src.lines()
            .filter(|l| !l.starts_with(['#', ' ']) && l.contains(" = "))
            .map(|l| l.split(" = ").next().unwrap())
            .collect()
    }

    #[test]
    fn every_language_has_every_key() {
        let base = keys(Lang::It.source());
        for lang in Lang::ALL {
            let k = keys(lang.source());
            for key in &base {
                assert!(k.contains(key), "{} misses `{key}`", lang.code());
            }
            assert_eq!(k.len(), base.len(), "{} has extra keys", lang.code());
        }
    }

    #[test]
    fn translates_and_falls_back() {
        let it = I18n::new(Lang::It);
        assert_eq!(it.tr("section-photo"), "Foto");
        assert_eq!(it.tr("does-not-exist"), "does-not-exist");
        assert_eq!(I18n::new(Lang::En).tr("action-undo"), "Undo");
    }
}
