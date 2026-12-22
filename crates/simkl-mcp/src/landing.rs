//! The page at `/`, and at `/jp` and so on in the other languages: what this
//! server is and the URL to add to Claude, with the head tags link previews
//! read.
//!
//! The icon and the link-preview image are PNGs rendered from the SVGs next
//! to them in `assets/`. The icon is Simkl's own mark, from simkl.com's
//! `safari-pinned-tab.svg`. The link-preview image draws Simkl's logo
//! (`assets/simkl-logo.png`) and the README's `docs/screenshots/title.png`.
//! After changing an SVG or the screenshot, render it again from the dev
//! shell:
//!
//! ```sh
//! resvg -w 512 -h 512 assets/icon.svg assets/icon.png
//! resvg --use-fonts-dir "$PLEX_FONTS" --use-fonts-dir "$FIRA_FONTS" assets/og.svg assets/og.png
//! ```

use askama::Template;
use axum::Router;
use axum::http::header::CONTENT_TYPE;
use axum::response::Html;
use axum::routing::get;

use crate::config::Config;
use crate::locale::Locale;

const ICON: &[u8] = include_bytes!("../assets/icon.png");
const OG_IMAGE: &[u8] = include_bytes!("../assets/og.png");

/// `templates/landing.html`, in one language.
#[derive(Template)]
#[template(path = "landing.html")]
struct LandingPage<'a> {
    /// The public origin, such as `https://simkl.xwx.cat`.
    origin: &'a str,
    locale: &'a Locale,
    /// Every language the page is served in, this one included.
    locales: &'a [Locale],
}

impl LandingPage<'_> {
    /// A message in the page's language.
    fn t(&self, id: &str) -> String {
        self.locale.message(id)
    }
}

/// Where the landing page is served in a language. Japanese is at `/jp`, as
/// on https://xwx.cat; the others are at their tag.
fn path(locale: &Locale) -> String {
    match locale.tag().as_str() {
        _ if locale.is_english() => "/".to_owned(),
        "ja" => "/jp".to_owned(),
        tag => format!("/{tag}"),
    }
}

/// Crawlers may index the landing pages and the images their link previews
/// use, and nothing else: `/authorize`, `/mcp` and the OAuth endpoints are
/// for MCP clients, not search results.
fn robots(locales: &[Locale]) -> String {
    let pages: String = locales
        .iter()
        .map(|locale| format!("Allow: {}$\n", path(locale)))
        .collect();
    format!("User-agent: *\n{pages}Allow: /icon.png\nAllow: /og.png\nDisallow: /\n")
}

/// The landing page in every language, `/robots.txt`, `/icon.png` and
/// `/og.png`.
///
/// The pages are rendered here, so that a bad language file or a missing
/// message stops the server at startup.
pub fn router(config: &Config) -> Router {
    let locales = Locale::all();
    let robots = robots(&locales);
    let pages = locales.iter().fold(Router::new(), |router, locale| {
        let page = LandingPage {
            origin: config.issuer(),
            locale,
            locales: &locales,
        };
        let html = Html(page.render().unwrap());
        router.route(&path(locale), get(|| async { html }))
    });
    pages
        .route("/robots.txt", get(|| async { robots }))
        .route(
            "/icon.png",
            get(|| async { ([(CONTENT_TYPE, "image/png")], ICON) }),
        )
        .route(
            "/og.png",
            get(|| async { ([(CONTENT_TYPE, "image/png")], OG_IMAGE) }),
        )
}

#[cfg(test)]
#[path = "landing_test.rs"]
mod tests;
