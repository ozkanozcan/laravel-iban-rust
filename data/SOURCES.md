# Data sources

## SEPA countries (`src/sepa.rs`)

`SEPA_COUNTRIES` is the list of IBAN country prefixes in the SEPA payment schemes' geographical scope, taken
from the European Payments Council document **EPC409-09, "EPC list of Countries in the SEPA Schemes' Geographical
Scope", version 8.0, issued 24 December 2025**, section 5 (the table with the IBAN country codes):

<https://www.europeanpaymentscouncil.eu/sites/default/files/kb/file/2025-12/EPC409-09%20EPC%20List%20of%20SEPA%20Scheme%20Countries%20v8.0.pdf>

The 42 prefixes are:

- 27 EU member states: AT, BE, BG, HR, CY, CZ, DK, EE, FI, FR, DE, GR, HU, IE, IT, LV, LT, LU, MT, NL, PL, PT, RO, SK,
  SI, ES, SE.
- 3 EEA countries: IS, LI, NO.
- 11 non-EEA SEPA countries: AL (Albania), AD, MD (Moldova), MC, ME (Montenegro), MK (North Macedonia), SM, RS
  (Serbia), CH, GB, VA.
- GI (Gibraltar), which has its own IBAN prefix in the EPC table.

Territories that share a prefix are covered by it: the French overseas territories (GF, GP, MQ, YT, RE, BL, MF, PM) use
`FR`, Guernsey, Jersey and the Isle of Man use `GB`, the Aland Islands use `FI`, the Azores and Madeira use `PT`
and the Canary Islands use `ES`.

Admission dates in the document: Albania and Montenegro (EPC Board, 21 November 2024), North Macedonia and Moldova (6
March 2025) and Serbia (22 May 2025). The document gives an earliest operational readiness date of 5 October 2025
for the first four and May 2026 for Serbia. They are in the list because the EPC list names them as SEPA countries.

Review the list when the EPC publishes a new version.

## IBAN registry (country lengths, BBAN structures, bank and branch positions)

Not stored in this crate. It comes from the [`iban_validate`](https://crates.io/crates/iban_validate) crate (version 5,
MIT OR Apache-2.0), which generates its tables from the SWIFT IBAN Registry. Which countries are known, and which
bank and branch identifiers are defined, therefore depends on the `iban_validate` release. A country that is not in
that release is rejected as [`IbanError::UnknownCountry`](../src/error.rs).

## Turkish bank codes

Not included. The Central Bank of the Republic of Turkiye (TCMB) publishes the participant lists of its payment
systems (EFT and FAST) as PDF and XML files, but no open data licence or reuse terms were found for them, so the
bank code to bank name mapping is left out. The IBAN's bank identifier (`TR33 0006 1...` has bank code `00061`) is still
available from `IbanNumber::bank_identifier()`.
