use laravel_rust_gtag::{GtagSettings, script};
use serde_json::json;

fn settings(id: &str) -> GtagSettings {
    GtagSettings {
        gtag_id: Some(id.into()),
        ..GtagSettings::default()
    }
}

#[test]
fn renders_the_tag_with_config_params() {
    let mut s = settings("G-ABC123");
    assert!(script(&s, None).contains("gtag('config', \"G-ABC123\");"));

    s.anonymize_ip = true;
    s.additional_config
        .insert("send_page_view".into(), json!(false));
    let html = script(&s, Some("n"));
    assert!(html.contains(r#"<script nonce="n" async src="https://www.googletagmanager.com/gtag/js?id=G-ABC123"></script>"#));
    assert!(
        html.contains(
            r#"gtag('config', "G-ABC123", {"anonymize_ip":true,"send_page_view":false});"#
        )
    );
}

#[test]
fn renders_nothing_when_disabled_or_invalid() {
    let mut s = settings("G-ABC123");
    s.enabled = false;
    assert_eq!(script(&s, None), "");
    for id in ["", "G-", "g-abc", "G-ab1", "GABC"] {
        assert_eq!(script(&settings(id), None), "", "{id}");
    }
    assert_eq!(script(&GtagSettings::default(), None), "");
}
