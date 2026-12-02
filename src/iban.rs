use std::fmt;
use std::str::FromStr;

use iban::{Iban, IbanLike, ParseBaseIbanError, ParseIbanError};

use crate::error::IbanError;
use crate::sepa;

/// A valid IBAN: right length, ISO 7064 mod 97-10 checksum and the BBAN structure of its country in
/// the SWIFT IBAN registry, as provided by the `iban_validate` crate.
///
/// Parsing is forgiving about input: spaces (and other whitespace) are removed and letters are
/// upper-cased, so both the electronic and the print format parse.
///
/// ```
/// use laravel_iban::IbanNumber;
///
/// let iban: IbanNumber = "tr33 0006 1005 1978 6457 8413 26".parse()?;
/// assert_eq!(iban.electronic(), "TR330006100519786457841326");
/// assert_eq!(iban.print(), "TR33 0006 1005 1978 6457 8413 26");
/// assert_eq!(iban.country_code(), "TR");
/// assert_eq!(iban.bank_identifier(), Some("00061"));
/// assert!(!iban.is_sepa());
/// # Ok::<(), laravel_iban::IbanError>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct IbanNumber(Iban);

impl IbanNumber {
    /// Parse and fully validate an IBAN.
    ///
    /// # Errors
    ///
    /// [`IbanError::InvalidFormat`], [`IbanError::InvalidChecksum`], [`IbanError::UnknownCountry`] or
    /// [`IbanError::InvalidBban`].
    pub fn parse(input: &str) -> Result<Self, IbanError> {
        let normalized: String = input
            .chars()
            .filter(|character| !character.is_whitespace())
            .map(|character| character.to_ascii_uppercase())
            .collect();

        match Iban::from_str(&normalized) {
            Ok(iban) => Ok(Self(iban)),
            Err(ParseIbanError::InvalidBaseIban { source }) => Err(match source {
                ParseBaseIbanError::InvalidFormat => IbanError::InvalidFormat,
                ParseBaseIbanError::InvalidChecksum => IbanError::InvalidChecksum,
            }),
            Err(ParseIbanError::InvalidBban(_)) => Err(IbanError::InvalidBban),
            Err(ParseIbanError::UnknownCountry(_)) => Err(IbanError::UnknownCountry),
        }
    }

    /// The electronic format: no spaces, upper case (`TR330006100519786457841326`).
    #[must_use]
    pub fn electronic(&self) -> &str {
        self.0.electronic_str()
    }

    /// The print format: groups of four characters separated by spaces (`TR33 0006 1005 1978 6457 8413 26`).
    #[must_use]
    pub fn print(&self) -> String {
        format!("{:#}", self.0)
    }

    /// The two-letter country code (`TR`).
    #[must_use]
    pub fn country_code(&self) -> &str {
        self.0.country_code()
    }

    /// The two check digits as text (`"33"`), keeping a leading zero.
    #[must_use]
    pub fn check_digits_str(&self) -> &str {
        self.0.check_digits_str()
    }

    /// The two check digits as a number.
    #[must_use]
    pub fn check_digits(&self) -> u8 {
        self.0.check_digits()
    }

    /// The Basic Bank Account Number: everything after the country code and check digits.
    #[must_use]
    pub fn bban(&self) -> &str {
        self.0.bban()
    }

    /// The bank identifier, for the countries whose registry entry defines one.
    #[must_use]
    pub fn bank_identifier(&self) -> Option<&str> {
        self.0.bank_identifier()
    }

    /// The branch identifier, for the countries whose registry entry defines one.
    #[must_use]
    pub fn branch_identifier(&self) -> Option<&str> {
        self.0.branch_identifier()
    }

    /// Whether the IBAN's country is in the SEPA scheme ([`is_sepa_country`](crate::is_sepa_country)).
    #[must_use]
    pub fn is_sepa(&self) -> bool {
        sepa::is_sepa_country(self.country_code())
    }

    /// The underlying `iban_validate` value.
    #[must_use]
    pub const fn as_inner(&self) -> &Iban {
        &self.0
    }
}

impl FromStr for IbanNumber {
    type Err = IbanError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}

impl TryFrom<&str> for IbanNumber {
    type Error = IbanError;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        Self::parse(input)
    }
}

impl From<IbanNumber> for String {
    fn from(iban: IbanNumber) -> Self {
        iban.electronic().to_owned()
    }
}

/// `{}` prints the electronic format, `{:#}` the print format.
impl fmt::Display for IbanNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            f.write_str(&self.print())
        } else {
            f.write_str(self.electronic())
        }
    }
}

impl fmt::Debug for IbanNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "IbanNumber({})", self.electronic())
    }
}

/// Whether the text is a valid IBAN, in either format.
#[must_use]
pub fn is_valid(input: &str) -> bool {
    IbanNumber::parse(input).is_ok()
}

/// The print format of a valid IBAN, or `None` when the text is not a valid IBAN.
#[must_use]
pub fn format_print(input: &str) -> Option<String> {
    IbanNumber::parse(input).ok().map(|iban| iban.print())
}

/// The electronic format of a valid IBAN, or `None` when the text is not a valid IBAN.
#[must_use]
pub fn format_electronic(input: &str) -> Option<String> {
    IbanNumber::parse(input).ok().map(|iban| iban.electronic().to_owned())
}
