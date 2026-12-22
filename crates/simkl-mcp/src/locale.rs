//! The languages the web pages are served in, one file each in `locales/`.
//!
//! The files are embedded at compile time. A message that a language lacks is
//! shown in English.

use std::borrow::Cow;
use std::collections::HashMap;
use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::http::request::Parts;
use fluent_langneg::{NegotiationStrategy, negotiate_languages, parse_accepted_languages};
use fluent_templates::fluent_bundle::FluentValue;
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

    /// The best language for an `Accept-Language` header, or English.
    fn negotiate(accept_language: &str) -> Self {
        let available: Vec<_> = MESSAGES.locales().collect();
        let english = MESSAGES.fallback();
        let best = negotiate_languages(
            &parse_accepted_languages(accept_language),
            &available,
            Some(&english),
            NegotiationStrategy::Lookup,
        );
        Self((*best[0]).clone())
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
        self.message_with(id, &[])
    }

    /// The message with this ID, with `values` for its `{ $name }`s.
    ///
    /// Panics like [`Locale::message`].
    pub fn message_with(&self, id: &str, values: &[(&'static str, &str)]) -> String {
        let values: HashMap<Cow<'static, str>, FluentValue> = values
            .iter()
            .map(|(name, value)| ((*name).into(), (*value).into()))
            .collect();
        MESSAGES
            .try_lookup_with_args(&self.0, id, &values)
            .unwrap_or_else(|| panic!("locales/en.ftl has no message {id:?}"))
    }
}

/// The language of the browser making the request, for pages without an
/// address per language.
impl<S: Sync> FromRequestParts<S> for Locale {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        let accept_language = parts
            .headers
            .get(ACCEPT_LANGUAGE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default();
        Ok(Self::negotiate(accept_language))
    }
}
