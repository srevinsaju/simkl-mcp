//! The languages the web pages are served in, one file each in `locales/`.
//!
//! The files are embedded at compile time. A message that a language lacks is
//! shown in English.

use fluent_templates::{LanguageIdentifier, Loader, static_loader};

static_loader! {
    static MESSAGES = {
        locales: "locales",
        fallback_language: "en",
    };
}

/// One language and its messages.
pub struct Locale(LanguageIdentifier);

impl Locale {
    /// Every language in `locales/`: English, then the others by tag.
    ///
    /// Panics if one of the files is not valid Fluent.
    pub fn all() -> Vec<Self> {
        let mut locales: Vec<_> = MESSAGES.locales().cloned().map(Self).collect();
        locales.sort_by_key(|locale| (!locale.is_english(), locale.tag()));
        locales
    }

    /// Whether this is the language that others fall back to.
    pub fn is_english(&self) -> bool {
        self.0 == *MESSAGES.fallback()
    }

    /// The BCP 47 tag, such as `ja`, for `lang` and `hreflang`.
    pub fn tag(&self) -> String {
        self.0.to_string()
    }

    /// The message with this ID.
    ///
    /// Panics if `en.ftl` lacks it, since every page needs all its messages.
    pub fn message(&self, id: &str) -> String {
        MESSAGES
            .try_lookup(&self.0, id)
            .unwrap_or_else(|| panic!("locales/en.ftl has no message {id:?}"))
    }
}
