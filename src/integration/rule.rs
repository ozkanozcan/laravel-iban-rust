use ::laravel::validation::{Field, RuleError, ValidationRule};

use crate::bic::BicCode;
use crate::error::IbanError;
use crate::policy::IbanPolicy;

#[derive(Debug, Clone)]
enum Restriction {
    /// Use the `iban` config section (`IBAN_ALLOWED_COUNTRIES`, `IBAN_SEPA_ONLY`).
    Configured,
    /// Use exactly this policy and ignore the config section.
    Explicit(IbanPolicy),
}

/// The IBAN validation rule: checksum, country length and BBAN structure, plus restrictions.
///
/// - `Iban::new()` applies the `iban` config section (`IBAN_ALLOWED_COUNTRIES`, `IBAN_SEPA_ONLY`),
///   so the [`IbanServiceProvider`](crate::IbanServiceProvider) must be registered.
/// - `Iban::sepa()` and `Iban::countries([..])` use their own restriction and ignore the config.
///   Chain [`within_sepa`](Self::within_sepa) or [`within_countries`](Self::within_countries) to
///   combine them.
///
/// The rule skips missing and blank values like the built-in rules, so add `required` when the
/// field is mandatory. Spaces in the submitted value are accepted.
///
/// ```ignore
/// #[laravel::input]
/// #[validate(anyone)]
/// pub struct Payout {
///     #[validate(required, Iban::countries(["TR", "DE"]))]
///     iban: String,
///     #[validate(Bic)]
///     bic: Option<String>,
/// }
/// ```
///
/// Replace the message like any rule's, with `Iban::sepa().message("...")`.
#[derive(Debug, Clone)]
pub struct Iban {
    restriction: Restriction,
}

impl Iban {
    /// Any valid IBAN, narrowed by the `iban` config section.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            restriction: Restriction::Configured,
        }
    }

    /// A valid IBAN from a SEPA country. Ignores the config section.
    #[must_use]
    pub fn sepa() -> Self {
        Self::explicit(IbanPolicy::new().sepa_only(true))
    }

    /// A valid IBAN from one of these two-letter countries. Ignores the config section.
    #[must_use]
    pub fn countries<I, S>(countries: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Self::explicit(IbanPolicy::new().countries(countries))
    }

    /// Also require a SEPA country, and stop using the config section.
    #[must_use]
    pub fn within_sepa(self) -> Self {
        Self::explicit(self.policy_or_default().sepa_only(true))
    }

    /// Also restrict to these countries, and stop using the config section.
    #[must_use]
    pub fn within_countries<I, S>(self, countries: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Self::explicit(self.policy_or_default().countries(countries))
    }

    fn explicit(policy: IbanPolicy) -> Self {
        Self {
            restriction: Restriction::Explicit(policy),
        }
    }

    fn policy_or_default(self) -> IbanPolicy {
        match self.restriction {
            Restriction::Configured => IbanPolicy::new(),
            Restriction::Explicit(policy) => policy,
        }
    }
}

impl Default for Iban {
    fn default() -> Self {
        Self::new()
    }
}

impl ValidationRule for Iban {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value.and_then(|value| value.as_str()) else {
            return Err(field.reject("The :attribute field must be a valid IBAN."));
        };

        let result = match &self.restriction {
            Restriction::Explicit(policy) => policy.check(value),
            Restriction::Configured => {
                let policy = ::laravel::resolve::<IbanPolicy>().await?;

                policy.check(value)
            }
        };

        match result {
            Ok(_) => Ok(()),
            Err(IbanError::CountryNotAllowed(_)) => {
                let policy = match &self.restriction {
                    Restriction::Explicit(policy) => policy.clone(),
                    Restriction::Configured => (*::laravel::resolve::<IbanPolicy>().await?).clone(),
                };

                Err(field.reject(format!(
                    "The :attribute field must be an IBAN from one of these countries: {}.",
                    policy.allowed_countries().join(", ")
                )))
            }
            Err(IbanError::NotSepa(_)) => {
                Err(field.reject("The :attribute field must be an IBAN from a SEPA country."))
            }
            Err(_) => Err(field.reject("The :attribute field must be a valid IBAN.")),
        }
    }
}

/// The BIC (SWIFT code) validation rule: 8 or 11 characters in the ISO 9362 structure.
///
/// Like [`Iban`] it skips missing and blank values, so combine it with `required` when needed.
///
/// ```ignore
/// #[validate(required, Bic)]
/// bic: String,
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct Bic;

impl ValidationRule for Bic {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if BicCode::parse(value).is_ok() => Ok(()),
            _ => Err(field.reject("The :attribute field must be a valid BIC (SWIFT code).")),
        }
    }
}
