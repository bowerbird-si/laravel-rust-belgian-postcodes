//! Belgian postcodes, municipalities, provinces and regions without a framework.
//!
//! A Rust port of [`optiosteam/belgian-region-zip`](https://github.com/optiosteam/belgian-region-zip)
//! 1.0.0. The embedded tables cover 11 ISO 3166-2:BE subdivisions, 1,149 postcodes and 565
//! administrative municipalities, with zero runtime dependencies and no file I/O.
//! Source: Statbel's CC BY 4.0 conversion table valid from 1 January 2025.
//! Community package, not affiliated with Laravel.
//!
//! # PHP parity entry points
//!
//! The three functions below correspond to `Optios\BelgianRegionZip\BelgianRegionZipHelper`:
//!
//! - [`regions`] — `BelgianRegionZipHelper::getRegions()`
//! - [`zip_codes_by_region_iso_code`] — `BelgianRegionZipHelper::getZipCodesByRegionIsoCode()`
//! - [`municipalities_by_zip_code`] — `BelgianRegionZipHelper::getMunicipalitiesByZipCode()`
//!
//! ```
//! use laravel_rust_belgian_postcodes_core::{
//!     IsoRegion, Language, Municipalities, Province, Region,
//!     municipalities_by_zip_code, postcode, postcodes_by_municipality,
//!     regions, zip_codes_by_region_iso_code,
//! };
//!
//! assert_eq!(regions().len(), 11);
//!
//! let brussels_zips = zip_codes_by_region_iso_code("BE-BRU")?;
//! assert_eq!(brussels_zips.len(), 22);
//! assert_eq!(brussels_zips[0], 1000);
//!
//! let brugge = municipalities_by_zip_code(8000, Some("BE-Vwv"), Some("nl"))?;
//! assert_eq!(brugge, Some(Municipalities::Single(&["Brugge"])));
//!
//! let entry = postcode(8000).expect("8000 is Brugge");
//! assert_eq!(entry.region, Region::Flanders);
//! assert_eq!(entry.province, Some(Province::WestFlanders));
//! assert_eq!(entry.iso_region, IsoRegion::WestFlanders);
//! assert_eq!(entry.iso_region.name(Language::Nl), "West-Vlaanderen");
//!
//! let matches = postcodes_by_municipality("Bruxelles");
//! assert_eq!(matches.len(), 6);
//! assert_eq!(matches[0].zip_code, 1000);
//! # Ok::<(), laravel_rust_belgian_postcodes_core::Error>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod error;
mod generated;
mod lookup;
mod types;

pub use crate::error::Error;
pub use crate::lookup::{
    all_postcodes, is_valid_postcode, iso_region_for_postcode, municipalities_by_zip_code, postcode,
    postcodes_by_municipality, postcodes_in_iso_region, postcodes_in_province, postcodes_in_region,
    province_for_postcode, region_for_postcode, regions, zip_codes_by_region_iso_code,
};
pub use crate::types::{
    BilingualMunicipalities, IsoRegion, Language, Municipalities, Postcode, Province, Region, RegionInfo,
};
