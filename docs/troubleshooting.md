# Troubleshooting

Diagnose lookup errors, unexpected bilingual results, Brussels province checks and changes to municipality results.

## `Error::InvalidIso3166RegionCode` on `"BE-VLG"` or `"BE-WAL"`

**Cause:** `zip_codes_by_region_iso_code()` and `IsoRegion::from_str()` accept the 11 ISO 3166-2:BE
postal subdivisions from `optiosteam/belgian-region-zip` (`BE-BRU` and the 10 provinces), not the
regional umbrella codes `BE-VLG` (Flanders) or `BE-WAL` (Wallonia).

**Fix:** Parse `Region` and call `postcodes_in_region()`:

```rust
use std::str::FromStr;
use laravel_rust_belgian_postcodes_core::{Region, postcodes_in_region};

let flanders = Region::from_str("BE-VLG").unwrap();
assert_eq!(postcodes_in_region(flanders).len(), 521);
```

The `Display` message for `Error::InvalidIso3166RegionCode` includes the caller's input verbatim
after ASCII uppercasing, matching the PHP exception. When writing the error to a plain-text log,
escape control characters in untrusted input. For example, format the error with `{:?}` to escape
control characters in the `code` field.

## `Error::ZipcodeDoesNotBelongToRegion` for a non-existent postcode

**Cause:** When `region_iso_code` is a valid Belgian subdivision (such as `Some("BE-BRU")`),
`municipalities_by_zip_code()` checks membership in that subdivision before checking whether the
postcode exists anywhere in Belgium. Passing `9999` with `Some("BE-BRU")` therefore returns
`Err(Error::ZipcodeDoesNotBelongToRegion)` instead of `Ok(None)`, matching PHP 1.0.0.

**Fix:** Check `is_valid_postcode(zip)` or `postcode(zip)` first when you need to distinguish
unknown postcodes from region mismatches.

## `municipalities_by_zip_code()` ignored an invalid region code

**Cause:** PHP's `BelgianRegionZipHelper::getMunicipalitiesByZipCode()` only validates membership
when `$regionIsoCode` exists in the region table; an unknown string such as `"INVALID"` falls
through to scanning every region. `municipalities_by_zip_code()` uses the same fallback.

**Fix:** Parse the region into `IsoRegion` first with `IsoRegion::from_str()`, then compare against
`postcode(zip).map(|p| p.iso_region)`.

## `province_for_postcode(1000)` returns `None`

**Cause:** Brussels-Capital (`1000..=1210`, `BE-BRU`) is one of Belgium's three constitutional
regions and is not part of any province.

**Fix:** Check `region_for_postcode(1000)` (`Some(Region::BrusselsCapital)`) or
`iso_region_for_postcode(1000)` (`Some(IsoRegion::Brussels)`).

## A lookup returns a different municipality or subdivision after upgrading

Version 0.2 uses Statbel's administrative municipality names as of 1 January 2025. For example,
`8000` returns `Brugge` in Dutch, and `2070` belongs to `BE-VOV` and returns
`Beveren-Kruibeke-Zwijndrecht`. Update expected names, postcode allowlists and cached lookup results
when upgrading. [Migration from 0.1](../CHANGELOG.md#migration-from-01).

## Container resolution fails in Laravel for Rust

**Cause:** Calling crate-root async helpers (`laravel_rust_belgian_postcodes::postcode()`, etc.)
outside an application scope or without registering `BelgianPostcodesServiceProvider` returns a
container resolution error.

**Fix:** Register `BelgianPostcodesServiceProvider::new()` in `Application::configure().with_providers(...)`,
or use `laravel_rust_belgian_postcodes::core::*` when no application context is needed.
