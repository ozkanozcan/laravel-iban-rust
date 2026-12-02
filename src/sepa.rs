//! SEPA membership, from the EPC list of SEPA scheme countries (see `data/SOURCES.md`).

/// IBAN country prefixes of the SEPA scheme, sorted. Source: EPC409-09 v8.0, 24 December 2025,
/// section 5. Territories that share a prefix (for example Guadeloupe and Martinique use `FR`,
/// Guernsey, Jersey and the Isle of Man use `GB`) are covered by it.
pub const SEPA_COUNTRIES: [&str; 42] = [
    "AD", "AL", "AT", "BE", "BG", "CH", "CY", "CZ", "DE", "DK", "EE", "ES", "FI", "FR", "GB", "GI", "GR", "HR", "HU",
    "IE", "IS", "IT", "LI", "LT", "LU", "LV", "MC", "MD", "ME", "MK", "MT", "NL", "NO", "PL", "PT", "RO", "RS", "SE",
    "SI", "SK", "SM", "VA",
];

/// Whether this two-letter IBAN country code belongs to the SEPA scheme. Case-insensitive.
///
/// ```
/// assert!(laravel_iban::is_sepa_country("de"));
/// assert!(!laravel_iban::is_sepa_country("TR"));
/// ```
#[must_use]
pub fn is_sepa_country(country: &str) -> bool {
    let country = country.trim().to_ascii_uppercase();

    SEPA_COUNTRIES.binary_search(&country.as_str()).is_ok()
}
