![Laravel Rust Gtag](banners/laravel-rust-gtag.png)

# Laravel Rust Gtag

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-gtag?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-gtag/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-gtag/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-gtag/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-gtag?style=flat-square)](LICENSE.md)

[Google tag (gtag.js)](https://developers.google.com/tag-platform/gtagjs) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-gtag](https://github.com/jeffersongoncalves/laravel-gtag). The settings live in the same `settings` rows (group `gtag`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-gtag = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_gtag::GtagSettings;

laravel_rust_settings::save(&GtagSettings {
    gtag_id: Some("G-ABC1234".into()),
    ..GtagSettings::default()
})
.await?;

// in your layout's <head>; "" when disabled or without a valid ID
let gtag = laravel_rust_gtag::render().await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `gtag_id` | `None` | Measurement ID (`G-XXXXXXX`, `AW-...`). Anything else renders nothing. |
| `enabled` | `true` | `false` renders nothing. |
| `anonymize_ip` | `false` | Adds `anonymize_ip: true` to the config. |
| `additional_config` | `{}` | Extra `gtag('config', id, {...})` parameters. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
