//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::IbanNumber`], [`crate::IbanPolicy`], [`crate::BicCode`]) never depends on it.

mod config;
mod provider;
mod rule;
#[cfg(feature = "minijinja")]
mod templates;

pub use config::IbanConfig;
pub use provider::IbanServiceProvider;
pub use rule::{Bic, Iban};
