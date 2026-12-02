use ::laravel::config::Section;

use crate::policy::IbanPolicy;

/// The `iban` configuration section, read from the environment (`config/iban.php`).
///
/// These restrictions apply to the plain [`Iban::new()`](crate::Iban::new) rule and to
/// [`IbanPolicy`] values built with [`policy`](Self::policy). Override single fields in `src/app.rs`
/// with `config.section_mut::<IbanConfig>().sepa_only = true`.
#[derive(Debug, Clone, Section)]
pub struct IbanConfig {
    /// Comma-separated two-letter country codes the `Iban` rule accepts, such as `TR,DE,FR`.
    /// Empty means every country.
    #[env("IBAN_ALLOWED_COUNTRIES", separator = ",")]
    pub allowed_countries: Vec<String>,
    /// Only accept IBANs from SEPA countries.
    #[env("IBAN_SEPA_ONLY", default = false)]
    pub sepa_only: bool,
}

impl IbanConfig {
    /// The framework-independent policy for this section.
    #[must_use]
    pub fn policy(&self) -> IbanPolicy {
        IbanPolicy::new()
            .countries(&self.allowed_countries)
            .sepa_only(self.sepa_only)
    }
}
