//! Google tag (gtag.js) for Laravel for Rust, configured from the database.
//!
//! [`GtagSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `gtag` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

use serde_json::{Map, Value};

/// The `gtag` settings group.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GtagSettings {
    /// Measurement ID (`G-XXXXXXX`, `AW-...`). Anything else = no script.
    pub gtag_id: Option<String>,
    pub enabled: bool,
    /// Adds `anonymize_ip: true` to the config.
    pub anonymize_ip: bool,
    /// Extra `gtag('config', ...)` parameters.
    pub additional_config: Map<String, Value>,
}

impl Default for GtagSettings {
    fn default() -> Self {
        Self {
            gtag_id: None,
            enabled: true,
            anonymize_ip: false,
            additional_config: Map::new(),
        }
    }
}

impl Settings for GtagSettings {
    const GROUP: &'static str = "gtag";
}

impl GtagSettings {
    /// Uppercase prefix, `-`, uppercase letters and digits (`G-ABC123`).
    #[must_use]
    pub fn has_valid_id(&self) -> bool {
        self.gtag_id
            .as_deref()
            .and_then(|id| id.split_once('-'))
            .is_some_and(|(prefix, rest)| {
                !prefix.is_empty()
                    && prefix.chars().all(|c| c.is_ascii_uppercase())
                    && !rest.is_empty()
                    && rest
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            })
    }
}

/// The gtag.js snippet, or `""` when disabled or without a valid ID.
#[must_use]
pub fn script(settings: &GtagSettings, nonce: Option<&str>) -> String {
    let Some(id) = settings
        .gtag_id
        .as_deref()
        .filter(|_| settings.enabled && settings.has_valid_id())
    else {
        return String::new();
    };
    let nonce = nonce_attribute(nonce);
    let mut params = Map::new();
    if settings.anonymize_ip {
        params.insert("anonymize_ip".into(), Value::Bool(true));
    }
    params.extend(settings.additional_config.clone());
    let config = if params.is_empty() {
        format!("gtag('config', {});", js(id))
    } else {
        format!("gtag('config', {}, {});", js(id), js(&params))
    };
    format!(
        r#"<!-- Google tag (gtag.js) -->
<script{nonce} async src="https://www.googletagmanager.com/gtag/js?id={id}"></script>
<script{nonce}>
    window.dataLayer = window.dataLayer || [];
    function gtag(){{dataLayer.push(arguments);}}
    gtag('js', new Date());
    {config}
</script>"#
    )
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<GtagSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
