# Getting started

Install laravel-rust-belgian-postcodes, look up Belgian postcodes, provinces and regions without a framework, and wire the provider into Laravel for Rust.

## Install

The Laravel adapter requires Laravel for Rust 0.3 and Rust 1.99 or newer:

```toml
[dependencies]
laravel-rust-belgian-postcodes = { git = "https://github.com/bowerbird-si/laravel-rust-belgian-postcodes" }
```

Programs without Laravel for Rust can depend on the zero-dependency core crate instead:

```toml
[dependencies]
laravel-rust-belgian-postcodes-core = { git = "https://github.com/bowerbird-si/laravel-rust-belgian-postcodes" }
```

## Look up postcodes without a framework

The tables are compiled into the binary. No file I/O or application setup is needed:

```rust
use laravel_rust_belgian_postcodes_core::{
    Error, IsoRegion, Language, Municipalities, Province, Region,
    municipalities_by_zip_code, postcode, postcodes_by_municipality,
    regions, zip_codes_by_region_iso_code,
};

fn main() -> Result<(), Error> {
    // All 11 ISO 3166-2:BE postal subdivisions (BE-BRU + 10 provinces).
    assert_eq!(regions().len(), 11);

    // Postcodes in a subdivision (ASCII case-insensitive).
    let brussels_zips = zip_codes_by_region_iso_code("be-bru")?;
    assert_eq!(brussels_zips.len(), 22);
    assert_eq!(brussels_zips[0], 1000);

    // Municipalities by postcode, optionally checked against a region and language.
    let brugge = municipalities_by_zip_code(8000, Some("BE-Vwv"), Some("nl"))?;
    assert_eq!(brugge, Some(Municipalities::Single(&["Brugge", "Koolkerke"])));

    // Typed bidirectional lookups.
    let entry = postcode(8000).unwrap();
    assert_eq!(entry.region, Region::Flanders);
    assert_eq!(entry.province, Some(Province::WestFlanders));
    assert_eq!(entry.iso_region, IsoRegion::WestFlanders);
    assert_eq!(entry.iso_region.name(Language::Nl), "West-Vlaanderen");

    let matches = postcodes_by_municipality("Bruxelles");
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].zip_code, 1000);
    Ok(())
}
```

## Use it in Laravel for Rust

Register `BelgianPostcodesServiceProvider` on your application builder:

```rust
use laravel::Application;
use laravel_rust_belgian_postcodes::BelgianPostcodesServiceProvider;

let _builder = Application::configure().with_providers(|providers| {
    providers.add(BelgianPostcodesServiceProvider::new());
});
```

Then inject `BelgianPostcodes` into a handler or call the async helpers in the crate root:

```rust
use laravel::container::Inject;
use laravel_rust_belgian_postcodes::{BelgianPostcodes, Region};

async fn route_by_region(postcodes: Inject<BelgianPostcodes>, zip: u16) -> Option<Region> {
    postcodes.region_for_postcode(zip)
}

async fn check_postcode(zip: u16) -> laravel::Result<bool> {
    laravel_rust_belgian_postcodes::is_valid_postcode(zip).await
}
```

The package has no environment variables or configuration keys.

## Next

- [Cookbook](cookbook.md): address validation, region routing, province dropdowns and reverse city search.
- [Migrating from PHP](migrating-from-php.md): exact mapping from `BelgianRegionZipHelper` and its exceptions.
- [Troubleshooting](troubleshooting.md): error variants, Brussels having no province, and upstream data notes.
