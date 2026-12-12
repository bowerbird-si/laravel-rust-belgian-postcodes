//! Quick start: the README shows this program, and CI builds and runs it.
//!
//! Lookups work without a Laravel application via `laravel_rust_belgian_postcodes::core`.
//! Inside a Laravel for Rust application, register `BelgianPostcodesServiceProvider` and inject
//! `BelgianPostcodes` or call the crate's async helpers.

use laravel_rust_belgian_postcodes::core::{
    Language, Municipalities, municipalities_by_zip_code, postcode, postcodes_by_municipality, regions,
    zip_codes_by_region_iso_code,
};

fn main() -> Result<(), laravel_rust_belgian_postcodes::Error> {
    // PHP: BelgianRegionZipHelper::getRegions()
    println!("{} Belgian ISO 3166-2 subdivisions", regions().len());

    // PHP: BelgianRegionZipHelper::getZipCodesByRegionIsoCode('BE-BRU')
    let brussels_zips = zip_codes_by_region_iso_code("BE-BRU")?;
    println!(
        "BE-BRU has {} postcodes (first: {})",
        brussels_zips.len(),
        brussels_zips[0]
    );

    // PHP: BelgianRegionZipHelper::getMunicipalitiesByZipCode(8000, 'BE-Vwv', 'nl')
    if let Some(Municipalities::Single(names)) = municipalities_by_zip_code(8000, Some("BE-Vwv"), Some("nl"))?
    {
        println!("8000 (nl): {}", names.join(", "));
    }

    // Typed bidirectional lookups: postcode -> region/province, and city -> postcodes.
    if let Some(entry) = postcode(1000) {
        println!(
            "1000 -> region={} ({}) nl={:?} fr={:?}",
            entry.region.name(Language::En),
            entry.iso_region,
            entry.nl,
            entry.fr
        );
    }

    let matches = postcodes_by_municipality("Bruxelles");
    let codes: Vec<String> = matches.iter().map(|p| p.zip_code.to_string()).collect();
    println!("Bruxelles -> {}", codes.join(", "));

    Ok(())
}
