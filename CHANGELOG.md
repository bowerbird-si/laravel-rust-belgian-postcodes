# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.5.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.4
Update both dependencies if you use the Laravel adapter.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-belgian-postcodes = "0.4"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-belgian-postcodes = "0.5"
```

If you use only `laravel-rust-belgian-postcodes-core`, update it to `"0.5"`. The core crate remains independent of Laravel.

## [0.4.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.3

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-belgian-postcodes = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-belgian-postcodes = "0.4"
```

If you use only `laravel-rust-belgian-postcodes-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.2

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-belgian-postcodes = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-belgian-postcodes = "0.3"
```

If you use only `laravel-rust-belgian-postcodes-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-14

### Changed

- **Breaking:** Use Statbel's postcode-to-REFNIS table valid from 1 January 2025. The 1,149
  postcodes map to 565 administrative municipalities, including post-merger names in Dutch and
  French. Postcode `2070` moves to East Flanders (`BE-VOV`). Add `1804`, `1931` and `7010`.
- **Breaking:** Both crates now use the SPDX licence expression `MIT AND CC-BY-4.0`. The Statbel
  data is attributed in [NOTICE](NOTICE), with the [CC BY 4.0 text](LICENSES/CC-BY-4.0.txt) included.

### Migration from 0.1

Update your dependency in `Cargo.toml`. Apply the same version change if you depend on
`laravel-rust-belgian-postcodes-core` directly.

Before (0.1):

```toml
laravel-rust-belgian-postcodes = "0.1"
```

After (0.2):

```toml
laravel-rust-belgian-postcodes = "0.2"
```

Update fixtures, filters and stored lookup results that use the old subdivision or locality names.

| Lookup | 0.1 | 0.2 |
| --- | --- | --- |
| `iso_region_for_postcode(2070)` | `IsoRegion::Antwerp` (`BE-VAN`) | `IsoRegion::EastFlanders` (`BE-VOV`) |
| Dutch municipalities for `2070` | `["Burcht", "Zwijndrecht"]` | `["Beveren-Kruibeke-Zwijndrecht"]` |
| Dutch municipalities for `8000` | `["Brugge", "Koolkerke"]` | `["Brugge"]` |
| Package licence | `MIT` | `MIT AND CC-BY-4.0` |

Postcode lookups now return administrative municipality names in place of pre-merger
sub-municipalities. When redistributing the embedded data, retain the Statbel attribution and
CC BY 4.0 licence information in [NOTICE](NOTICE).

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
