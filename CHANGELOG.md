# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.1.1] - 2026-12-12

### Changed

- Use a generated reverse municipality index with the same matching and result ordering.
- Check the installed Composer pin before generating data and verify the generated Rust file against its SHA-256 digest.
- Document how to escape untrusted ISO region codes in plain-text logs while preserving PHP exception messages.

## [0.1.0] - 2026-12-12

Requires `laravel-rust` 0.3 for the adapter crate; `laravel-rust-belgian-postcodes-core` has zero runtime dependencies.

### Added

- Framework-free core crate (`laravel-rust-belgian-postcodes-core`) with static tables generated from `optiosteam/belgian-region-zip` 1.0.0 (`scripts/embed-data`), covering all 11 ISO 3166-2:BE postal subdivisions and 1,146 Belgian postcodes.
- Typed `Region` (`BrusselsCapital`, `Flanders`, `Wallonia`), `Province`, `IsoRegion`, `Language`, `Municipalities`, `BilingualMunicipalities`, `Postcode`, `RegionInfo`, and `Error` (`#[non_exhaustive]`).
- Full PHP 1.0.0 parity entry points (`regions`, `zip_codes_by_region_iso_code`, `municipalities_by_zip_code`) verified against 1,196 PHP-generated conformance fixtures, plus bidirectional lookups (`postcode`, `is_valid_postcode`, `region_for_postcode`, `province_for_postcode`, `iso_region_for_postcode`, `postcodes_in_iso_region`, `postcodes_in_province`, `postcodes_in_region`, `postcodes_by_municipality`, `all_postcodes`).
- Laravel for Rust 0.3 adapter (`laravel-rust-belgian-postcodes`) with `BelgianPostcodesServiceProvider`, injectable `BelgianPostcodes` service, and async container helpers.
- User documentation (`docs/`), `docs/home.toml`, and compiled quickstart example.
