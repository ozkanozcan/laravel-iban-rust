use std::fmt;
use std::str::FromStr;

use crate::error::BicError;

/// A BIC (SWIFT code, ISO 9362) with a valid structure: 4 letters institution code, 2 letters country
/// code, 2 letters or digits location code and an optional 3 letters or digits branch code.
///
/// Only the structure is checked, the code is not looked up in the SWIFT directory, and the
/// country code is not checked against the ISO 3166 list. Whitespace is removed and letters are
/// upper-cased.
///
/// ```
/// use laravel_iban::BicCode;
///
/// let bic: BicCode = "deutdeff500".parse()?;
/// assert_eq!(bic.institution_code(), "DEUT");
/// assert_eq!(bic.country_code(), "DE");
/// assert_eq!(bic.location_code(), "FF");
/// assert_eq!(bic.branch_code(), Some("500"));
/// assert_eq!(BicCode::parse("DEUTDEFF")?.bic11(), "DEUTDEFFXXX");
/// # Ok::<(), laravel_iban::BicError>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct BicCode(String);

impl BicCode {
    /// Parse and validate the structure of a BIC.
    ///
    /// # Errors
    ///
    /// A [`BicError`] naming the part that is wrong.
    pub fn parse(input: &str) -> Result<Self, BicError> {
        let value: String = input
            .chars()
            .filter(|character| !character.is_whitespace())
            .map(|character| character.to_ascii_uppercase())
            .collect();

        if !value.is_ascii() || !matches!(value.len(), 8 | 11) {
            return Err(BicError::InvalidLength);
        }

        let bytes = value.as_bytes();

        if !bytes[..4].iter().all(u8::is_ascii_uppercase) {
            return Err(BicError::InvalidInstitutionCode);
        }
        if !bytes[4..6].iter().all(u8::is_ascii_uppercase) {
            return Err(BicError::InvalidCountryCode);
        }
        if !bytes[6..8].iter().all(u8::is_ascii_alphanumeric) {
            return Err(BicError::InvalidLocationCode);
        }
        if !bytes[8..].iter().all(u8::is_ascii_alphanumeric) {
            return Err(BicError::InvalidBranchCode);
        }

        Ok(Self(value))
    }

    /// The code as written: 8 or 11 characters, upper case.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The 4-letter institution (bank) code.
    #[must_use]
    pub fn institution_code(&self) -> &str {
        &self.0[..4]
    }

    /// The 2-letter country code.
    #[must_use]
    pub fn country_code(&self) -> &str {
        &self.0[4..6]
    }

    /// The 2-character location code.
    #[must_use]
    pub fn location_code(&self) -> &str {
        &self.0[6..8]
    }

    /// The 3-character branch code, when the BIC has 11 characters.
    #[must_use]
    pub fn branch_code(&self) -> Option<&str> {
        self.0.get(8..).filter(|branch| !branch.is_empty())
    }

    /// The 8-character form (institution, country and location).
    #[must_use]
    pub fn bic8(&self) -> &str {
        &self.0[..8]
    }

    /// The 11-character form, with `XXX` (head office) when there is no branch code.
    #[must_use]
    pub fn bic11(&self) -> String {
        format!("{}{}", self.bic8(), self.branch_code().unwrap_or("XXX"))
    }

    /// Whether the location code marks a test BIC (second location character `0`).
    #[must_use]
    pub fn is_test(&self) -> bool {
        self.location_code().ends_with('0')
    }
}

impl FromStr for BicCode {
    type Err = BicError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}

impl fmt::Display for BicCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for BicCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BicCode({})", self.0)
    }
}

/// Whether the text has the structure of a BIC.
#[must_use]
pub fn is_valid_bic(input: &str) -> bool {
    BicCode::parse(input).is_ok()
}
