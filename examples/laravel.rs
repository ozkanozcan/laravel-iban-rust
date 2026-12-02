//! A payout form validated with the IBAN and BIC rules.
//!
//! ```shell
//! IBAN_ALLOWED_COUNTRIES=TR,DE cargo run --example laravel
//! ```

use laravel::Application;
use laravel::prelude::*;
use laravel_iban::{Bic, Iban, IbanServiceProvider};

#[laravel::input]
#[validate(anyone)]
struct Payout {
    #[validate(required, Iban::new())]
    iban: String,
    #[validate(Bic)]
    bic: Option<String>,
    #[validate(Iban::sepa())]
    refund_iban: Option<String>,
}

async fn payout(Valid(form): Valid<Payout>) -> String {
    format!("Paying out to {}", form.iban)
}

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(IbanServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/payout", payout);
            });
        })
        .create();

    app.boot().await?;
    println!("Application booted with IBAN validation.");

    Ok(())
}
