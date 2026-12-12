//! The injectable [`BelgianPostcodes`] service for Laravel for Rust.

use laravel_rust_belgian_postcodes_core::{
    Error, IsoRegion, Municipalities, Postcode, Province, Region, RegionInfo,
};

/// Injectable service for Belgian postcodes, municipalities, provinces and regions.
///
/// Registered as a singleton by [`crate::BelgianPostcodesServiceProvider`]. Inject it with
/// `Inject<BelgianPostcodes>` in handlers or resolve it through the async helpers in the crate
/// root. For programs without a Laravel application, call [`crate::core`] directly.
///
/// PHP equivalent: `Optios\BelgianRegionZip\BelgianRegionZipHelper`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BelgianPostcodes {
    _private: (),
}

impl BelgianPostcodes {
    /// Creates a new [`BelgianPostcodes`] service handle.
    #[must_use]
    pub const fn new() -> Self {
        Self { _private: () }
    }

    /// Returns all 11 Belgian ISO 3166-2 postal subdivisions with `en`, `nl`, and `fr` names.
    ///
    /// PHP: `BelgianRegionZipHelper::getRegions()`.
    #[must_use]
    pub const fn regions(&self) -> &'static [RegionInfo] {
        laravel_rust_belgian_postcodes_core::regions()
    }

    /// Returns all postcodes in an ISO 3166-2 postal subdivision (ASCII case-insensitive).
    ///
    /// PHP: `BelgianRegionZipHelper::getZipCodesByRegionIsoCode($regionIsoCode)`.
    pub fn zip_codes_by_region_iso_code(&self, region_iso_code: &str) -> Result<&'static [u16], Error> {
        laravel_rust_belgian_postcodes_core::zip_codes_by_region_iso_code(region_iso_code)
    }

    /// Returns municipalities for a postcode, optionally filtered by ISO 3166-2 region and
    /// language.
    ///
    /// PHP: `BelgianRegionZipHelper::getMunicipalitiesByZipCode($zipCode, $regionIsoCode, $languageCode)`.
    pub fn municipalities_by_zip_code(
        &self,
        zip_code: u16,
        region_iso_code: Option<&str>,
        language_code: Option<&str>,
    ) -> Result<Option<Municipalities>, Error> {
        laravel_rust_belgian_postcodes_core::municipalities_by_zip_code(
            zip_code,
            region_iso_code,
            language_code,
        )
    }

    /// Looks up full metadata for a Belgian postcode.
    #[must_use]
    pub fn postcode(&self, zip_code: u16) -> Option<&'static Postcode> {
        laravel_rust_belgian_postcodes_core::postcode(zip_code)
    }

    /// Returns `true` if `zip_code` exists in the dataset.
    #[must_use]
    pub fn is_valid_postcode(&self, zip_code: u16) -> bool {
        laravel_rust_belgian_postcodes_core::is_valid_postcode(zip_code)
    }

    /// Returns the constitutional [`Region`] for a postcode, or `None` if unknown.
    #[must_use]
    pub fn region_for_postcode(&self, zip_code: u16) -> Option<Region> {
        laravel_rust_belgian_postcodes_core::region_for_postcode(zip_code)
    }

    /// Returns the [`Province`] for a postcode, or `None` for Brussels-Capital or unknown codes.
    #[must_use]
    pub fn province_for_postcode(&self, zip_code: u16) -> Option<Province> {
        laravel_rust_belgian_postcodes_core::province_for_postcode(zip_code)
    }

    /// Returns the [`IsoRegion`] subdivision for a postcode, or `None` if unknown.
    #[must_use]
    pub fn iso_region_for_postcode(&self, zip_code: u16) -> Option<IsoRegion> {
        laravel_rust_belgian_postcodes_core::iso_region_for_postcode(zip_code)
    }

    /// Returns all postcodes in an [`IsoRegion`] subdivision, in ascending order.
    #[must_use]
    pub const fn postcodes_in_iso_region(&self, iso_region: IsoRegion) -> &'static [u16] {
        laravel_rust_belgian_postcodes_core::postcodes_in_iso_region(iso_region)
    }

    /// Returns all postcodes in a [`Province`], in ascending order.
    #[must_use]
    pub const fn postcodes_in_province(&self, province: Province) -> &'static [u16] {
        laravel_rust_belgian_postcodes_core::postcodes_in_province(province)
    }

    /// Returns all postcodes in a constitutional [`Region`], sorted ascending.
    #[must_use]
    pub fn postcodes_in_region(&self, region: Region) -> Vec<u16> {
        laravel_rust_belgian_postcodes_core::postcodes_in_region(region)
    }

    /// Reverse lookup: finds all postcodes matching a Dutch or French municipality name
    /// (case-insensitive, trimmed).
    #[must_use]
    pub fn postcodes_by_municipality(&self, name: &str) -> Vec<&'static Postcode> {
        laravel_rust_belgian_postcodes_core::postcodes_by_municipality(name)
    }

    /// Returns all 1,146 Belgian postcodes in ascending `zip_code` order.
    #[must_use]
    pub const fn all_postcodes(&self) -> &'static [Postcode] {
        laravel_rust_belgian_postcodes_core::all_postcodes()
    }
}
