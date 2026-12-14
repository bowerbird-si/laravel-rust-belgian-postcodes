//! Belgian postcodes, municipalities, provinces and regions for
//! [Laravel for Rust](https://github.com/laravel/rust-framework).
//!
//! A Rust port of [`optiosteam/belgian-region-zip`](https://github.com/optiosteam/belgian-region-zip)
//! 1.0.0. Source: Statbel's CC BY 4.0 postcode conversion table valid from 1 January 2025.
//! The embedded tables and framework-free lookups live in
//! [`laravel_rust_belgian_postcodes_core`] (re-exported as [`core`]); this crate adds
//! [`BelgianPostcodesServiceProvider`], the injectable [`BelgianPostcodes`] service, and async
//! container helpers. Community package, not affiliated with Laravel.
//!
//! Register the provider on the application builder, then inject [`BelgianPostcodes`] or call the
//! helpers from inside the application scope:
//!
//! ```
//! use laravel::Application;
//! use laravel_rust_belgian_postcodes::BelgianPostcodesServiceProvider;
//!
//! let _builder = Application::configure().with_providers(|providers| {
//!     providers.add(BelgianPostcodesServiceProvider::new());
//! });
//! ```
//!
//! ```
//! use laravel::container::Inject;
//! use laravel_rust_belgian_postcodes::{BelgianPostcodes, Region};
//!
//! async fn shipping_region(postcodes: Inject<BelgianPostcodes>, zip: u16) -> Option<Region> {
//!     postcodes.region_for_postcode(zip)
//! }
//! # let _ = shipping_region;
//! ```

#![cfg_attr(
    all(doctest, user_docs),
    doc = include_str!("../../../README.md"),
    doc = include_str!("../../../docs/index.md"),
    doc = include_str!("../../../docs/getting-started.md"),
    doc = include_str!("../../../docs/cookbook.md"),
    doc = include_str!("../../../docs/migrating-from-php.md"),
    doc = include_str!("../../../docs/troubleshooting.md")
)]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod provider;
mod service;

pub use laravel_rust_belgian_postcodes_core as core;
pub use laravel_rust_belgian_postcodes_core::{
    BilingualMunicipalities, Error, IsoRegion, Language, Municipalities, Postcode, Province, Region,
    RegionInfo,
};

pub use crate::provider::BelgianPostcodesServiceProvider;
pub use crate::service::BelgianPostcodes;

/// Resolves the [`BelgianPostcodes`] service from the active Laravel for Rust application
/// container.
///
/// Returns an error if called outside an active Laravel application context or when
/// [`BelgianPostcodesServiceProvider`] was not registered.
pub async fn belgian_postcodes() -> laravel::Result<laravel::container::Inject<BelgianPostcodes>> {
    if laravel::context::Context::current().is_none() {
        return Err(laravel::Error::msg(
            "BelgianPostcodes cannot be resolved outside a Laravel application context; register BelgianPostcodesServiceProvider inside an application scope or use laravel_rust_belgian_postcodes::core",
        ));
    }
    laravel::resolve::<BelgianPostcodes>().await
}

macro_rules! helper {
    ($(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty => |$service:ident| $body:expr) => {
        $(#[$doc])*
        pub async fn $name($($arg: $ty),*) -> laravel::Result<$ret> {
            let $service = crate::belgian_postcodes().await?;
            Ok($body)
        }
    };
}

helper!(
    /// Returns all 11 Belgian ISO 3166-2 postal subdivisions.
    /// PHP: `BelgianRegionZipHelper::getRegions()`.
    regions() -> &'static [RegionInfo] => |service| service.regions()
);

helper!(
    /// Returns all postcodes in an ISO 3166-2 postal subdivision (ASCII case-insensitive).
    /// PHP: `BelgianRegionZipHelper::getZipCodesByRegionIsoCode($regionIsoCode)`.
    zip_codes_by_region_iso_code(region_iso_code: &str) -> Result<&'static [u16], Error> => |service| {
        service.zip_codes_by_region_iso_code(region_iso_code)
    }
);

helper!(
    /// Returns municipalities for a postcode, optionally filtered by ISO 3166-2 region and
    /// language.
    /// PHP: `BelgianRegionZipHelper::getMunicipalitiesByZipCode($zipCode, $regionIsoCode, $languageCode)`.
    municipalities_by_zip_code(
        zip_code: u16,
        region_iso_code: Option<&str>,
        language_code: Option<&str>
    ) -> Result<Option<Municipalities>, Error> => |service| {
        service.municipalities_by_zip_code(zip_code, region_iso_code, language_code)
    }
);

helper!(
    /// Looks up full metadata for a Belgian postcode.
    postcode(zip_code: u16) -> Option<&'static Postcode> => |service| service.postcode(zip_code)
);

helper!(
    /// Returns `true` if `zip_code` exists in the dataset.
    is_valid_postcode(zip_code: u16) -> bool => |service| service.is_valid_postcode(zip_code)
);

helper!(
    /// Returns the constitutional [`Region`] for a postcode, or `None` if unknown.
    region_for_postcode(zip_code: u16) -> Option<Region> => |service| service.region_for_postcode(zip_code)
);

helper!(
    /// Returns the [`Province`] for a postcode, or `None` for Brussels-Capital or unknown codes.
    province_for_postcode(zip_code: u16) -> Option<Province> => |service| service.province_for_postcode(zip_code)
);

helper!(
    /// Returns the [`IsoRegion`] subdivision for a postcode, or `None` if unknown.
    iso_region_for_postcode(zip_code: u16) -> Option<IsoRegion> => |service| {
        service.iso_region_for_postcode(zip_code)
    }
);

helper!(
    /// Returns all postcodes in an [`IsoRegion`] subdivision, in ascending order.
    postcodes_in_iso_region(iso_region: IsoRegion) -> &'static [u16] => |service| {
        service.postcodes_in_iso_region(iso_region)
    }
);

helper!(
    /// Returns all postcodes in a [`Province`], in ascending order.
    postcodes_in_province(province: Province) -> &'static [u16] => |service| {
        service.postcodes_in_province(province)
    }
);

helper!(
    /// Returns all postcodes in a constitutional [`Region`], sorted ascending.
    postcodes_in_region(region: Region) -> Vec<u16> => |service| service.postcodes_in_region(region)
);

helper!(
    /// Reverse lookup: finds all postcodes matching a Dutch or French municipality name.
    postcodes_by_municipality(name: &str) -> Vec<&'static Postcode> => |service| {
        service.postcodes_by_municipality(name)
    }
);

helper!(
    /// Returns all 1,149 Belgian postcodes in ascending `zip_code` order.
    all_postcodes() -> &'static [Postcode] => |service| service.all_postcodes()
);
