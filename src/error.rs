use thiserror::Error;

/// Why an IBAN was rejected.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IbanError {
    /// Wrong length or characters for any IBAN.
    #[error("the value does not have the format of an IBAN")]
    InvalidFormat,
    /// The ISO 7064 mod 97-10 check digits do not match.
    #[error("the IBAN check digits are wrong")]
    InvalidChecksum,
    /// The BBAN does not follow the country's structure in the SWIFT IBAN registry.
    #[error("the IBAN does not follow the BBAN structure of its country")]
    InvalidBban,
    /// The country code is not in the SWIFT IBAN registry.
    #[error("the IBAN country is not in the registry")]
    UnknownCountry,
    /// A valid IBAN, but from a country the policy does not allow.
    #[error("IBANs from {0} are not allowed")]
    CountryNotAllowed(String),
    /// A valid IBAN, but not from a SEPA country, and the policy requires one.
    #[error("{0} is not a SEPA country")]
    NotSepa(String),
}

impl IbanError {
    /// `true` when the value is not a valid IBAN at all, `false` when it is valid but a policy
    /// ([`CountryNotAllowed`](Self::CountryNotAllowed), [`NotSepa`](Self::NotSepa)) rejected it.
    #[must_use]
    pub const fn is_malformed(&self) -> bool {
        !matches!(self, Self::CountryNotAllowed(_) | Self::NotSepa(_))
    }
}

/// Why a BIC (SWIFT code) was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum BicError {
    /// A BIC has 8 or 11 characters.
    #[error("a BIC has 8 or 11 characters")]
    InvalidLength,
    /// Characters 1 to 4 (institution code) must be letters.
    #[error("the BIC institution code must be 4 letters")]
    InvalidInstitutionCode,
    /// Characters 5 and 6 (country code) must be letters.
    #[error("the BIC country code must be 2 letters")]
    InvalidCountryCode,
    /// Characters 7 and 8 (location code) must be letters or digits.
    #[error("the BIC location code must be 2 letters or digits")]
    InvalidLocationCode,
    /// Characters 9 to 11 (branch code) must be letters or digits.
    #[error("the BIC branch code must be 3 letters or digits")]
    InvalidBranchCode,
}
