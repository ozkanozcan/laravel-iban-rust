# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.4] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.3] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.1.2] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.1] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.1.0] - 2026-12-02

First release, the Laravel Rust counterpart of [`globalcitizen/php-iban`](https://github.com/globalcitizen/php-iban) and
the Laravel IBAN validation rules.

### Added

- `IbanNumber`: parse and validate an IBAN (length, mod 97-10 checksum and the country's BBAN structure from the
  SWIFT IBAN registry, through `iban_validate`), electronic and print formats, country code, check digits, BBAN and,
  where the registry defines them, bank and branch identifiers.
- SEPA membership (`is_sepa_country`, `IbanNumber::is_sepa`, `SEPA_COUNTRIES`) from the EPC list of SEPA scheme
  countries, documented in `data/SOURCES.md`.
- `IbanPolicy`: allowed-countries and SEPA-only restrictions.
- `BicCode`: BIC/SWIFT code structure validation (ISO 9362, 8 or 11 characters).
- `laravel` feature (default): `IbanConfig` section (`IBAN_ALLOWED_COUNTRIES`, `IBAN_SEPA_ONLY`),
  `IbanServiceProvider`, the `Iban` rule (`Iban::new()`, `Iban::sepa()`, `Iban::countries([..])`) and the `Bic` rule.
- `minijinja` feature (default): the `iban` and `iban_electronic` template filters.

Examples are in [`examples/`](examples).
