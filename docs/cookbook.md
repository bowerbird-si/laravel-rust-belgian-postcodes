# Cookbook

End-to-end recipes for Belgian address forms, regional shipping rules, province pickers and reverse city-to-postcode lookups.

The snippets below use `laravel_rust_belgian_postcodes_core`. Inside a Laravel for Rust
application, inject `BelgianPostcodes` or call the matching async helpers in
`laravel_rust_belgian_postcodes`.

## Route shipping or tax logic by Belgian region

Goal: determine whether a customer postcode belongs to Flanders, Wallonia, or Brussels-Capital,
and handle unknown postcodes explicitly.

```rust
use laravel_rust_belgian_postcodes_core::{Region, region_for_postcode};

fn carrier_zone(zip: u16) -> Option<&'static str> {
    match region_for_postcode(zip)? {
        Region::BrusselsCapital => Some("brussels-metro"),
        Region::Flanders => Some("flanders"),
        Region::Wallonia => Some("wallonia"),
        _ => None,
    }
}

assert_eq!(carrier_zone(1000), Some("brussels-metro"));
assert_eq!(carrier_zone(8000), Some("flanders"));
assert_eq!(carrier_zone(4000), Some("wallonia"));
assert_eq!(carrier_zone(9999), None);
```

`Region` is `#[non_exhaustive]`, so include a fallback arm in external crates.

## Populate a localized province and Brussels picker

Goal: build a `<select>` list of all 11 Belgian ISO 3166-2 subdivisions in the user's display
language (`en`, `nl`, or `fr`), preserving the order of PHP's `getRegions()`.

```rust
use laravel_rust_belgian_postcodes_core::{Language, regions};

let options: Vec<(&str, &str)> = regions()
    .iter()
    .map(|info| (info.iso_code, info.name(Language::Fr)))
    .collect();

assert_eq!(options.len(), 11);
assert_eq!(options[0], ("BE-BRU", "Bruxelles"));
assert_eq!(options[5], ("BE-WLG", "Liège"));
```

Iterating `regions()` reads a static slice and allocates only when collected.

## Validate that a postcode matches a selected province

Goal: check user-submitted form fields (`zip_code` and `region_iso_code`) and report typed errors
for invalid region codes versus mismatched postcodes.

```rust
use std::str::FromStr;
use laravel_rust_belgian_postcodes_core::{Error, IsoRegion, postcode};

fn validate_address(zip: u16, region_code: &str) -> Result<&'static [&'static str], Error> {
    let expected = IsoRegion::from_str(region_code)?;
    match postcode(zip) {
        Some(entry) if entry.iso_region == expected => Ok(entry.nl),
        _ => Err(Error::ZipcodeDoesNotBelongToRegion {
            zip_code: zip,
            region_iso_code: expected.iso_code().to_owned(),
        }),
    }
}

assert_eq!(validate_address(8000, "be-vwv"), Ok(&["Brugge"][..]));
assert!(matches!(
    validate_address(8000, "BE-BRU"),
    Err(Error::ZipcodeDoesNotBelongToRegion { zip_code: 8000, .. })
));
assert!(matches!(
    validate_address(8000, "INVALID"),
    Err(Error::InvalidIso3166RegionCode { .. })
));
```

`municipalities_by_zip_code()` only enforces region membership when `region_iso_code` is a known
subdivision and looks up the postcode without filtering by subdivision otherwise. Parsing
`IsoRegion` with `IsoRegion::from_str()` first rejects invalid ISO codes before checking the
postcode.

## Reverse lookup: find postcodes for a city name

Goal: given a city name typed in Dutch or French, list all matching Belgian postcodes in ascending
order.

```rust
use laravel_rust_belgian_postcodes_core::{Province, postcodes_by_municipality};

let brussels = postcodes_by_municipality("Bruxelles");
assert_eq!(brussels.len(), 6);
assert_eq!(brussels[0].zip_code, 1000);
assert_eq!(brussels[0].province, None);

let brugge = postcodes_by_municipality("  brugge ");
assert_eq!(brugge.len(), 4);
assert_eq!(brugge[0].zip_code, 8000);
assert_eq!(brugge[0].province, Some(Province::WestFlanders));
```

`postcodes_by_municipality()` trims whitespace, matches case-insensitively against both `nl` and
`fr` lists, and returns an empty vector for empty or unknown names.

## Collect every postcode in a region or province

Goal: build an allowlist of all postcodes in Flanders or in a single province.

```rust
use laravel_rust_belgian_postcodes_core::{
    Province, Region, postcodes_in_province, postcodes_in_region,
};

let west_flanders = postcodes_in_province(Province::WestFlanders);
assert_eq!(west_flanders.len(), 104);
assert_eq!(west_flanders[0], 8000);

let flanders = postcodes_in_region(Region::Flanders);
assert_eq!(flanders.len(), 521);
assert!(flanders.windows(2).all(|pair| pair[0] < pair[1]));
```
