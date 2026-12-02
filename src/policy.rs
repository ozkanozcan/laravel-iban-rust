use crate::error::IbanError;
use crate::iban::IbanNumber;
use crate::sepa;

/// Extra requirements on top of a valid IBAN: an allowed-countries list and/or SEPA membership.
///
/// ```
/// use laravel_iban::IbanPolicy;
///
/// let policy = IbanPolicy::new().countries(["TR", "DE"]);
/// assert!(policy.check("DE89 3704 0044 0532 0130 00").is_ok());
/// assert!(policy.check("FR1420041010050500013M02606").is_err());
///
/// assert!(IbanPolicy::new().sepa_only(true).check("FR1420041010050500013M02606").is_ok());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IbanPolicy {
    countries: Vec<String>,
    sepa_only: bool,
}

impl IbanPolicy {
    /// A policy that accepts every valid IBAN.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Only accept these two-letter country codes (case-insensitive, blanks ignored). An empty list
    /// means every country.
    #[must_use]
    pub fn countries<I, S>(mut self, countries: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.countries = countries
            .into_iter()
            .map(|country| country.as_ref().trim().to_ascii_uppercase())
            .filter(|country| !country.is_empty())
            .collect();
        self
    }

    /// Require a SEPA country. Combined with [`countries`](Self::countries) both must hold.
    #[must_use]
    pub const fn sepa_only(mut self, sepa_only: bool) -> Self {
        self.sepa_only = sepa_only;
        self
    }

    /// The allowed country codes, upper case. Empty means every country.
    #[must_use]
    pub fn allowed_countries(&self) -> &[String] {
        &self.countries
    }

    /// Whether SEPA membership is required.
    #[must_use]
    pub const fn requires_sepa(&self) -> bool {
        self.sepa_only
    }

    /// Parse the text as an IBAN and apply the policy.
    ///
    /// # Errors
    ///
    /// Any [`IbanError`]: a malformed IBAN, [`IbanError::CountryNotAllowed`] or [`IbanError::NotSepa`].
    pub fn check(&self, input: &str) -> Result<IbanNumber, IbanError> {
        let iban = IbanNumber::parse(input)?;

        self.allows(&iban)?;

        Ok(iban)
    }

    /// Apply the policy to an IBAN that is already valid.
    ///
    /// # Errors
    ///
    /// [`IbanError::CountryNotAllowed`] or [`IbanError::NotSepa`].
    pub fn allows(&self, iban: &IbanNumber) -> Result<(), IbanError> {
        let country = iban.country_code();

        if !self.countries.is_empty() && !self.countries.iter().any(|allowed| allowed == country) {
            return Err(IbanError::CountryNotAllowed(country.to_owned()));
        }

        if self.sepa_only && !sepa::is_sepa_country(country) {
            return Err(IbanError::NotSepa(country.to_owned()));
        }

        Ok(())
    }
}
