//! The Laravel Rust integration: config, provider, validation rules and template filters.
#![cfg(feature = "laravel")]

use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_iban::{Bic, Iban, IbanConfig, IbanPolicy, IbanServiceProvider};
use serde_json::json;

const TURKISH: &str = "TR33 0006 1005 1978 6457 8413 26";
const GERMAN: &str = "DE89370400440532013000";
const FRENCH: &str = "FR1420041010050500013M02606";

#[laravel::input]
#[validate(anyone)]
struct Open {
    #[validate(required, Iban::new())]
    iban: String,
}

#[laravel::input]
#[validate(anyone)]
struct Sepa {
    #[validate(Iban::sepa().message("SEPA only, please."))]
    iban: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
struct Countries {
    #[validate(Iban::countries(["TR", "DE"]))]
    iban: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
struct Combined {
    #[validate(Iban::countries(["TR", "DE"]).within_sepa())]
    iban: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
struct Swift {
    #[validate(required, Bic)]
    bic: String,
}

#[laravel::input]
#[validate(anyone)]
struct OptionalSwift {
    #[validate(Bic)]
    bic: Option<String>,
}

async fn ok() -> &'static str {
    "ok"
}

async fn open(Valid(_): Valid<Open>) -> &'static str {
    ok().await
}
async fn sepa(Valid(_): Valid<Sepa>) -> &'static str {
    ok().await
}
async fn countries(Valid(_): Valid<Countries>) -> &'static str {
    ok().await
}
async fn combined(Valid(_): Valid<Combined>) -> &'static str {
    ok().await
}
async fn swift(Valid(_): Valid<Swift>) -> &'static str {
    ok().await
}
async fn optional_swift(Valid(_): Valid<OptionalSwift>) -> &'static str {
    ok().await
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(IbanServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/open", open);
                route.post("/sepa", sepa);
                route.post("/countries", countries);
                route.post("/combined", combined);
                route.post("/swift", swift);
                route.post("/optional-swift", optional_swift);
            });
        })
}

#[laravel::test]
async fn the_config_section_has_defaults() {
    let app = configure().create();

    let section = app.config().section::<IbanConfig>().clone();

    assert!(section.allowed_countries.is_empty());
    assert!(!section.sepa_only);
    assert_eq!(section.policy(), IbanPolicy::new());
}

#[laravel::test]
async fn the_config_section_reads_the_environment() {
    let app = configure()
        .with_envs([("IBAN_ALLOWED_COUNTRIES", "tr, de"), ("IBAN_SEPA_ONLY", "true")])
        .create();

    let section = app.config().section::<IbanConfig>().clone();

    assert_eq!(section.allowed_countries, ["tr", "de"]);
    assert!(section.sepa_only);
    assert_eq!(section.policy().allowed_countries(), ["TR", "DE"]);
    assert!(section.policy().requires_sepa());
}

#[laravel::test]
async fn the_policy_is_a_container_singleton() {
    let app = configure().with_envs([("IBAN_ALLOWED_COUNTRIES", "TR")]).create();

    let policy = app.resolve::<IbanPolicy>().await;

    assert_eq!(policy.allowed_countries(), ["TR"]);
}

#[laravel::test]
async fn the_plain_rule_accepts_any_valid_iban_in_either_format() {
    let app = configure().create();

    for iban in [TURKISH, GERMAN, FRENCH, "gb29 nwbk 6016 1331 9268 19"] {
        app.post("/api/open").json(json!({ "iban": iban })).await.assert_ok();
    }
}

#[laravel::test]
async fn the_plain_rule_rejects_invalid_ibans_as_field_errors() {
    let app = configure().create();

    for iban in [
        "TR33 0006 1005 1978 6457 8413 27",
        "not an iban",
        "DE89",
        "ZZ47ABCD1234567890123",
    ] {
        let response = app.post("/api/open").json(json!({ "iban": iban })).await;

        response.assert_status(422);
        assert!(
            response.text().contains("The iban field must be a valid IBAN."),
            "{iban}"
        );
    }

    app.post("/api/open")
        .json(json!({ "iban": 12345 }))
        .await
        .assert_status(422);
    app.post("/api/open").json(json!({})).await.assert_status(422);
}

#[laravel::test]
async fn the_plain_rule_uses_the_configured_countries() {
    let app = configure().with_envs([("IBAN_ALLOWED_COUNTRIES", "TR,DE")]).create();

    app.post("/api/open").json(json!({ "iban": TURKISH })).await.assert_ok();
    app.post("/api/open").json(json!({ "iban": GERMAN })).await.assert_ok();

    let response = app.post("/api/open").json(json!({ "iban": FRENCH })).await;
    response.assert_status(422);
    assert!(response.text().contains("TR, DE"));
}

#[laravel::test]
async fn the_plain_rule_uses_the_configured_sepa_switch() {
    let app = configure().with_envs([("IBAN_SEPA_ONLY", "true")]).create();

    app.post("/api/open").json(json!({ "iban": GERMAN })).await.assert_ok();

    let response = app.post("/api/open").json(json!({ "iban": TURKISH })).await;
    response.assert_status(422);
    assert!(response.text().contains("SEPA"));
}

#[laravel::test]
async fn the_sepa_rule_ignores_the_config_and_can_carry_a_custom_message() {
    let app = configure().with_envs([("IBAN_ALLOWED_COUNTRIES", "TR")]).create();

    app.post("/api/sepa").json(json!({ "iban": FRENCH })).await.assert_ok();

    let response = app.post("/api/sepa").json(json!({ "iban": TURKISH })).await;
    response.assert_status(422);
    assert!(response.text().contains("SEPA only, please."));

    // Blank and missing values are skipped, like the built-in rules.
    app.post("/api/sepa").json(json!({})).await.assert_ok();
    app.post("/api/sepa").json(json!({ "iban": "" })).await.assert_ok();
}

#[laravel::test]
async fn the_countries_rule_allows_only_the_listed_countries() {
    let app = configure().create();

    app.post("/api/countries")
        .json(json!({ "iban": TURKISH }))
        .await
        .assert_ok();
    app.post("/api/countries")
        .json(json!({ "iban": GERMAN }))
        .await
        .assert_ok();

    let response = app.post("/api/countries").json(json!({ "iban": FRENCH })).await;
    response.assert_status(422);
    assert!(
        response
            .text()
            .contains("must be an IBAN from one of these countries: TR, DE.")
    );

    app.post("/api/countries")
        .json(json!({ "iban": "TR33 0006 1005 1978 6457 8413 27" }))
        .await
        .assert_status(422);
}

#[laravel::test]
async fn countries_and_sepa_combine() {
    let app = configure().create();

    app.post("/api/combined")
        .json(json!({ "iban": GERMAN }))
        .await
        .assert_ok();
    app.post("/api/combined")
        .json(json!({ "iban": TURKISH }))
        .await
        .assert_status(422);
    app.post("/api/combined")
        .json(json!({ "iban": FRENCH }))
        .await
        .assert_status(422);
}

#[laravel::test]
async fn the_bic_rule_checks_the_iso_9362_structure() {
    let app = configure().create();

    for bic in ["DEUTDEFF", "DEUTDEFF500", "tcZbtr2axxx", "BOFAUS3N"] {
        app.post("/api/swift").json(json!({ "bic": bic })).await.assert_ok();
    }

    for bic in [
        "DEUTDEF",
        "DEUTDEFF5",
        "1234DEFF",
        "DEUT12FF",
        "DEUTDEFF5-0",
        "hello world",
    ] {
        let response = app.post("/api/swift").json(json!({ "bic": bic })).await;

        response.assert_status(422);
        assert!(response.text().contains("must be a valid BIC"), "{bic}");
    }

    app.post("/api/swift").json(json!({})).await.assert_status(422);
    app.post("/api/optional-swift").json(json!({})).await.assert_ok();
    app.post("/api/optional-swift")
        .json(json!({ "bic": "nope" }))
        .await
        .assert_status(422);
}

#[cfg(feature = "minijinja")]
#[laravel::test]
async fn templates_get_the_iban_filters() {
    let app = configure()
        .with_views(|views, _| {
            views.namespace("iban_tests", "tests/views");
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/account", async || {
                    view(
                        "iban_tests::account",
                        data! { iban => "tr330006100519786457841326", bad => "<b>nope</b>" },
                    )
                });
            });
        })
        .create();

    app.get("/account")
        .await
        .assert_ok()
        .assert_see(r#"<p class="print">TR33 0006 1005 1978 6457 8413 26</p>"#)
        .assert_see(r#"<p class="electronic">TR330006100519786457841326</p>"#)
        .assert_see(r#"<p class="raw">&lt;b&gt;nope&lt;/b&gt;</p>"#)
        .assert_see(r#"<p class="missing">[]</p>"#);
}
