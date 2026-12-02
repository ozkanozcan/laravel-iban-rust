//! IBAN and BIC validation for [Laravel Rust](https://laravel.com/rust).
//!
//! The crate has two layers:
//!
//! - The **core** ([`IbanNumber`], [`IbanPolicy`], [`BicCode`], [`is_sepa_country`]) does not depend
//!   on any framework and compiles with `--no-default-features`. The country lengths, BBAN
//!   structures and bank/branch positions come from the SWIFT IBAN registry as shipped by the
//!   [`iban_validate`](https://crates.io/crates/iban_validate) crate, which this crate wraps.
//! - The **`laravel` feature** (on by default) adds the integration in [`integration`]: a config
//!   section, the [`IbanServiceProvider`], the [`Iban`] and [`Bic`] validation rules and, with the
//!   `minijinja` feature, the `iban` template filter.

mod bic;
mod error;
mod iban;
mod policy;
mod sepa;

#[cfg(feature = "laravel")]
pub mod integration;

pub use bic::{BicCode, is_valid_bic};
pub use error::{BicError, IbanError};
pub use iban::{IbanNumber, format_electronic, format_print, is_valid};
pub use policy::IbanPolicy;
pub use sepa::{SEPA_COUNTRIES, is_sepa_country};

#[cfg(feature = "laravel")]
pub use integration::{Bic, Iban, IbanConfig, IbanServiceProvider};
