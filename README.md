# laravel-iban

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

IBAN and BIC/SWIFT validation for [Laravel Rust](https://laravel.com/rust): checksum and country-specific structure checks, electronic and print formatting, bank and branch identifiers, SEPA membership, allowed-country restrictions, validation rules and a template filter. It is the Rust counterpart of [`globalcitizen/php-iban`](https://github.com/globalcitizen/php-iban) and the Laravel IBAN validation rules. The IBAN registry comes from the [`iban_validate`](https://crates.io/crates/iban_validate) crate, which this crate wraps.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x and 0.2.x) is pre-1.0 and its API may change. All framework code lives in the `integration` module behind the `laravel` feature, so a framework change only touches that layer. The validation core does not depend on the framework.

## Installation

```shell
cargo add laravel-iban
```

Without the framework (core only):

```shell
cargo add laravel-iban --no-default-features
```

## Register the provider

Laravel Rust has no package auto-discovery. Add the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_iban::IbanServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(IbanServiceProvider);
})
```

It registers the `iban` config section, an `IbanPolicy` singleton and the template filters.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `IBAN_ALLOWED_COUNTRIES` | empty (all) | Comma-separated country codes the plain `Iban::new()` rule accepts, such as `TR,DE,FR`. |
| `IBAN_SEPA_ONLY` | `false` | Only accept IBANs from SEPA countries with the plain `Iban::new()` rule. |

## Validation rules

```rust
use laravel_iban::{Bic, Iban};

#[laravel::input]
#[validate(anyone)]
pub struct Payout {
    #[validate(required, Iban::new())]          // any valid IBAN, narrowed by the config
    iban: String,
    #[validate(Iban::sepa())]                   // SEPA countries only
    refund_iban: Option<String>,
    #[validate(Iban::countries(["TR", "DE"]))]  // only these countries
    local_iban: Option<String>,
    #[validate(Bic)]                            // ISO 9362 structure
    bic: Option<String>,
}
```

- `Iban::new()` applies `IBAN_ALLOWED_COUNTRIES` and `IBAN_SEPA_ONLY`. `Iban::sepa()` and `Iban::countries([..])` use their own restriction and ignore the config. Combine them with `Iban::countries(["TR", "DE"]).within_sepa()` or `Iban::sepa().within_countries([..])`.
- Spaces and lower case in the submitted value are accepted. Missing and blank values are skipped like the built-in rules, so add `required` when the field is mandatory.
- Replace a message like any rule's: `Iban::sepa().message("Use a euro account.")`.

## Template filters

With the `minijinja` feature (default):

```html
{{ account.iban|iban }}             {# TR33 0006 1005 1978 6457 8413 26 #}
{{ account.iban|iban_electronic }}  {# TR330006100519786457841326 #}
```

A value that is not a valid IBAN is printed unchanged.

## Plain Rust

```rust
use laravel_iban::{BicCode, IbanNumber, IbanPolicy};

let iban: IbanNumber = "tr33 0006 1005 1978 6457 8413 26".parse()?;
assert_eq!(iban.electronic(), "TR330006100519786457841326");
assert_eq!(iban.print(), "TR33 0006 1005 1978 6457 8413 26");
assert_eq!(iban.country_code(), "TR");
assert_eq!(iban.check_digits(), 33);
assert_eq!(iban.bank_identifier(), Some("00061"));
assert!(!iban.is_sepa());

let policy = IbanPolicy::new().countries(["TR", "DE"]);
assert!(policy.check("FR1420041010050500013M02606").is_err());

let bic = BicCode::parse("DEUTDEFF500")?;
assert_eq!(bic.country_code(), "DE");
assert_eq!(BicCode::parse("DEUTDEFF")?.bic11(), "DEUTDEFFXXX");
```

Errors are typed (`IbanError`, `BicError`), for example `IbanError::InvalidChecksum` or `IbanError::NotSepa("TR".into())`.

## What is checked

- **IBAN**: length and characters, the ISO 7064 mod 97-10 check digits and the BBAN structure of the country, from the SWIFT IBAN registry as shipped by `iban_validate` 5. Countries missing from that release are rejected as `UnknownCountry`. Bank and branch identifiers exist only where the registry defines them (Turkey has a bank identifier but no branch identifier).
- **SEPA**: the 42 IBAN prefixes in the EPC list of SEPA scheme countries (EPC409-09 v8.0, December 2025). See [`data/SOURCES.md`](data/SOURCES.md).
- **BIC**: only the structure (4 letters, 2 letters, 2 letters or digits, optional 3 letters or digits). A BIC is not looked up in the SWIFT directory and its country code is not checked against ISO 3166.
- **Turkish bank names** are not included: no openly licensed official list was found (see `data/SOURCES.md`).

## Feature flags

| Feature | Default | Adds |
| --- | --- | --- |
| `laravel` | yes | Config section, provider and the `Iban` and `Bic` rules. |
| `minijinja` | yes | The `iban` and `iban_electronic` template filters (needs `laravel`). |

## Testing

```shell
cargo test
cargo test --no-default-features
```

The tests use the IBAN registry examples of more than 70 countries and drive the rules through the framework's own testing utilities.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-iban-rust): I reply within one working day.

## License

MIT. The wrapped `iban_validate` crate is licensed MIT OR Apache-2.0.
