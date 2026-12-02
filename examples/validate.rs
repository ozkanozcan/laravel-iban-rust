//! Validate, format and inspect IBANs and BICs without the framework.
//!
//! ```shell
//! cargo run --example validate --no-default-features
//! ```

use laravel_iban::{BicCode, IbanNumber, IbanPolicy};

fn main() {
    match IbanNumber::parse("tr33 0006 1005 1978 6457 8413 26") {
        Ok(iban) => {
            println!("electronic: {}", iban.electronic());
            println!("print:      {}", iban.print());
            println!("country:    {}", iban.country_code());
            println!("check:      {}", iban.check_digits_str());
            println!("bank:       {:?}", iban.bank_identifier());
            println!("branch:     {:?}", iban.branch_identifier());
            println!("sepa:       {}", iban.is_sepa());
        }
        Err(error) => println!("invalid: {error}"),
    }

    let policy = IbanPolicy::new().countries(["TR", "DE"]).sepa_only(false);
    println!("{:?}", policy.check("FR1420041010050500013M02606"));

    println!("{:?}", BicCode::parse("DEUTDEFF500"));
}
