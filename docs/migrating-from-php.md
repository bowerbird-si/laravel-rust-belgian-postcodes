# Migrating from PHP

Map every optiosteam/belgian-region-zip method, return shape and exception to its Rust equivalent, and avoid common migration traps.

## Call mapping

| PHP (`BelgianRegionZipHelper`) | Rust core crate | Rust Laravel adapter |
| --- | --- | --- |
| `getRegions()` | `regions()` | `laravel_rust_belgian_postcodes::regions().await?` |
| `getZipCodesByRegionIsoCode($code)` | `zip_codes_by_region_iso_code(code)` | `laravel_rust_belgian_postcodes::zip_codes_by_region_iso_code(code).await??` |
| `getMunicipalitiesByZipCode($zip)` | `municipalities_by_zip_code(zip, None, None)` | `laravel_rust_belgian_postcodes::municipalities_by_zip_code(zip, None, None).await??` |
| `getMunicipalitiesByZipCode($zip, $reg, 'nl')` | `municipalities_by_zip_code(zip, Some(reg), Some("nl"))` | same via crate-root helper |
| `getMunicipalitiesByZipCode($zip, $reg, 'fr')` | `municipalities_by_zip_code(zip, Some(reg), Some("fr"))` | same via crate-root helper |
| `InvalidIso3166RegionCodeException` | `Error::InvalidIso3166RegionCode { code }` | same (`Error`) |
| `ZipcodeDoesNotBelongToRegionException` | `Error::ZipcodeDoesNotBelongToRegion { zip_code, region_iso_code }` | same (`Error`) |

Error `Display` strings match PHP's exception messages verbatim, including ASCII-uppercasing of the
region code (`"BE-XXX is not a valid 3166 iso code for Belgium"` and
`"Zip code 8000 does not belong to region BE-BRU"`).

## Differences from PHP

Postcode lists and municipality lookups use Statbel's CC BY 4.0 conversion table valid from
1 January 2025. It covers 1,149 postcodes and 565 administrative municipalities. Use `BE-VOV` for
`2070` and allow `1804`, `1931` and `7010` in postcode validation. The Dutch and French arrays are
aligned by REFNIS code when a postcode has multiple municipalities.
[Dataset attribution](../NOTICE) · [Parity matrix](../parity.toml).

- **Typed return enum:** PHP's `getMunicipalitiesByZipCode()` returns either `string[]`,
  `['nl' => string[], 'fr' => string[]]`, or `null`. Rust returns
  `Result<Option<Municipalities>, Error>`, where `Municipalities::Single(&[&str])` holds a single
  language and `Municipalities::Bilingual(BilingualMunicipalities)` holds both `nl` and `fr`.
- **Unsigned `u16` postcodes:** PHP accepts any `int` (and throws `TypeError` for strings under
  `strict_types = 1`). Rust takes `u16`, covering all four-digit postcodes (`1000..=9992`) and
  boundary values (`0`, `999`, `9999`).
- **Static embedded data.** Rust looks up compiled tables with no runtime file I/O.

Rust also adds typed bidirectional lookups (`Region`, `Province`, `IsoRegion`, `postcode()`,
`postcodes_in_region()`, `postcodes_in_province()`, `postcodes_by_municipality()`).

## Before and after

```php
use Optios\BelgianRegionZip\BelgianRegionZipHelper;

$zips = BelgianRegionZipHelper::getZipCodesByRegionIsoCode('be-bru');
$names = BelgianRegionZipHelper::getMunicipalitiesByZipCode(8000, 'BE-Vwv', 'nl');
$both = BelgianRegionZipHelper::getMunicipalitiesByZipCode(1000);
```

```rust
use laravel_rust_belgian_postcodes_core::{
    Error, Municipalities, municipalities_by_zip_code, zip_codes_by_region_iso_code,
};

fn main() -> Result<(), Error> {
    let zips = zip_codes_by_region_iso_code("be-bru")?;
    assert_eq!(zips.len(), 22);

    let names = municipalities_by_zip_code(8000, Some("BE-Vwv"), Some("nl"))?;
    assert_eq!(names, Some(Municipalities::Single(&["Brugge"])));

    let both = municipalities_by_zip_code(1000, None, None)?.unwrap();
    let pair = both.as_bilingual().unwrap();
    assert_eq!(pair.nl, &["Brussel"]);
    assert_eq!(pair.fr, &["Bruxelles"]);
    Ok(())
}
```

## Migration traps

- **Invalid region in `getMunicipalitiesByZipCode()`:** PHP does *not* throw
  `InvalidIso3166RegionCodeException` when `$regionIsoCode` is unrecognized in
  `getMunicipalitiesByZipCode()`; it ignores the region and scans all regions. `municipalities_by_zip_code()`
  preserves that behaviour for parity. If you want strict region validation, parse `IsoRegion` with
  `FromStr` first (see [Cookbook](cookbook.md#validate-that-a-postcode-matches-a-selected-province)).
- **Region-level codes (`BE-VLG`, `BE-WAL`):** PHP's `getZipCodesByRegionIsoCode()` only accepts the
  11 subdivision codes in `belgian_region_iso3166.json` (`BE-BRU` and the 10 provinces). Passing
  `"BE-VLG"` returns `Err(Error::InvalidIso3166RegionCode)`. Use `postcodes_in_region(Region::Flanders)`
  for constitutional regions.
- **Unrecognized language codes:** Passing `"en"`, `"de"`, or `""` to `municipalities_by_zip_code()`
  returns `Municipalities::Bilingual` (both `nl` and `fr`), matching PHP's `switch` default.
