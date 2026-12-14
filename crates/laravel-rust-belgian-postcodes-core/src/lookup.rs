//! Lookup functions matching `BelgianRegionZipHelper` and bidirectional Belgian postcode queries.

use std::str::FromStr;

use crate::error::Error;
use crate::generated::{MUNICIPALITY_INDEX, POSTCODES, REGIONS};
use crate::types::{IsoRegion, Municipalities, Postcode, Province, Region, RegionInfo};

/// Returns all 11 Belgian ISO 3166-2 postal subdivisions with `en`, `nl`, and `fr` names, in
/// upstream file order.
///
/// PHP: `BelgianRegionZipHelper::getRegions()`.
///
/// ```
/// use laravel_rust_belgian_postcodes_core::regions;
///
/// let all = regions();
/// assert_eq!(all.len(), 11);
/// assert_eq!(all[0].iso_code, "BE-BRU");
/// assert_eq!(all[0].nl, "Brussel");
/// ```
#[must_use]
pub const fn regions() -> &'static [RegionInfo] {
    &REGIONS
}

/// Returns all postcodes belonging to a Belgian ISO 3166-2 postal subdivision, in ascending order.
///
/// `region_iso_code` is matched ASCII case-insensitively (`strtoupper` in PHP). Unknown codes
/// return [`Error::InvalidIso3166RegionCode`] with the uppercased input.
///
/// PHP: `BelgianRegionZipHelper::getZipCodesByRegionIsoCode($regionIsoCode)`.
///
/// ```
/// use laravel_rust_belgian_postcodes_core::zip_codes_by_region_iso_code;
///
/// let bru = zip_codes_by_region_iso_code("be-bru")?;
/// assert_eq!(bru.first(), Some(&1000));
/// assert_eq!(bru.last(), Some(&1210));
/// assert!(zip_codes_by_region_iso_code("BE-XXX").is_err());
/// # Ok::<(), laravel_rust_belgian_postcodes_core::Error>(())
/// ```
pub fn zip_codes_by_region_iso_code(region_iso_code: &str) -> Result<&'static [u16], Error> {
    let iso = IsoRegion::from_str(region_iso_code)?;
    Ok(iso.zip_codes())
}

/// Returns the municipalities for a Belgian postcode, optionally filtered by ISO 3166-2 region and
/// language.
///
/// PHP: `BelgianRegionZipHelper::getMunicipalitiesByZipCode($zipCode, $regionIsoCode, $languageCode)`.
///
/// Names come from the Statbel conversion table valid from 1 January 2025.
///
/// The lookup handles optional inputs as follows:
/// - `language_code` is matched ASCII case-insensitively: `"nl"` returns
///   [`Municipalities::Single`] with Dutch names, `"fr"` returns [`Municipalities::Single`] with
///   French names, and `None` or any other string returns [`Municipalities::Bilingual`].
/// - If `region_iso_code` is `Some` and parses as one of the 11 Belgian ISO 3166-2 subdivisions
///   (ASCII case-insensitively), and `zip_code` does not belong to that subdivision, this returns
///   `Err(Error::ZipcodeDoesNotBelongToRegion { .. })` (even when `zip_code` does not exist in
///   Belgium at all).
/// - If `region_iso_code` is `None` or is not a recognized Belgian ISO 3166-2 code, the postcode
///   is looked up without filtering by subdivision and `Ok(None)` is returned when `zip_code` is
///   unknown. For compile-time region validation, use [`postcode`] and [`IsoRegion`].
///
/// ```
/// use laravel_rust_belgian_postcodes_core::{Municipalities, municipalities_by_zip_code};
///
/// let both = municipalities_by_zip_code(1000, None, None)?.expect("1000 exists");
/// assert_eq!(both.as_bilingual().map(|b| (b.nl, b.fr)), Some((&["Brussel"][..], &["Bruxelles"][..])));
///
/// let nl = municipalities_by_zip_code(8000, Some("BE-Vwv"), Some("nl"))?;
/// assert_eq!(nl, Some(Municipalities::Single(&["Brugge"])));
///
/// let merged = municipalities_by_zip_code(2070, Some("BE-VOV"), Some("nl"))?;
/// assert_eq!(merged, Some(Municipalities::Single(&["Beveren-Kruibeke-Zwijndrecht"])));
/// assert!(municipalities_by_zip_code(8000, Some("BE-BRU"), None).is_err());
/// assert_eq!(municipalities_by_zip_code(9999, None, None)?, None);
/// # Ok::<(), laravel_rust_belgian_postcodes_core::Error>(())
/// ```
pub fn municipalities_by_zip_code(
    zip_code: u16,
    region_iso_code: Option<&str>,
    language_code: Option<&str>,
) -> Result<Option<Municipalities>, Error> {
    let valid_region = region_iso_code.and_then(IsoRegion::parse_borrowed);

    let entry = postcode(zip_code);
    if let Some(expected) = valid_region {
        match entry {
            Some(found) if found.iso_region == expected => {
                return Ok(Some(select_language(found, language_code)));
            }
            _ => {
                return Err(Error::ZipcodeDoesNotBelongToRegion {
                    zip_code,
                    region_iso_code: expected.iso_code().to_owned(),
                });
            }
        }
    }

    Ok(entry.map(|found| select_language(found, language_code)))
}

fn select_language(entry: &'static Postcode, language_code: Option<&str>) -> Municipalities {
    match language_code {
        Some(lang) if lang.eq_ignore_ascii_case("nl") => Municipalities::Single(entry.nl),
        Some(lang) if lang.eq_ignore_ascii_case("fr") => Municipalities::Single(entry.fr),
        _ => Municipalities::Bilingual(entry.bilingual()),
    }
}

/// Looks up full metadata for a Belgian postcode (`O(log n)` binary search, zero allocations).
///
/// Returns `None` if `zip_code` is not one of the 1,149 postcodes in the Statbel table.
///
/// ```
/// use laravel_rust_belgian_postcodes_core::{Province, Region, postcode};
///
/// let antwerp = postcode(2000).expect("2000 is Antwerpen");
/// assert_eq!(antwerp.region, Region::Flanders);
/// assert_eq!(antwerp.province, Some(Province::Antwerp));
/// assert_eq!(antwerp.nl, &["Antwerpen"]);
/// ```
#[must_use]
pub fn postcode(zip_code: u16) -> Option<&'static Postcode> {
    POSTCODES
        .binary_search_by_key(&zip_code, |entry| entry.zip_code)
        .ok()
        .map(|idx| &POSTCODES[idx])
}

/// Returns `true` if `zip_code` exists in the dataset.
#[must_use]
pub fn is_valid_postcode(zip_code: u16) -> bool {
    postcode(zip_code).is_some()
}

/// Returns the constitutional [`Region`] (`BrusselsCapital`, `Flanders`, or `Wallonia`) for a
/// postcode, or `None` if unknown.
#[must_use]
pub fn region_for_postcode(zip_code: u16) -> Option<Region> {
    postcode(zip_code).map(|entry| entry.region)
}

/// Returns the [`Province`] for a postcode, or `None` if the postcode is in Brussels-Capital or
/// unknown.
#[must_use]
pub fn province_for_postcode(zip_code: u16) -> Option<Province> {
    postcode(zip_code).and_then(|entry| entry.province)
}

/// Returns the ISO 3166-2 [`IsoRegion`] subdivision for a postcode, or `None` if unknown.
#[must_use]
pub fn iso_region_for_postcode(zip_code: u16) -> Option<IsoRegion> {
    postcode(zip_code).map(|entry| entry.iso_region)
}

/// Returns all postcodes in an [`IsoRegion`] subdivision, in ascending order.
///
/// Typed, infallible counterpart to [`zip_codes_by_region_iso_code`].
#[must_use]
pub const fn postcodes_in_iso_region(iso_region: IsoRegion) -> &'static [u16] {
    iso_region.zip_codes()
}

/// Returns all postcodes in a [`Province`], in ascending order.
#[must_use]
pub const fn postcodes_in_province(province: Province) -> &'static [u16] {
    province.zip_codes()
}

/// Returns all postcodes in a constitutional [`Region`] (`BrusselsCapital`, `Flanders`, or
/// `Wallonia`), sorted in ascending numerical order.
#[must_use]
pub fn postcodes_in_region(region: Region) -> Vec<u16> {
    let mut zips: Vec<u16> = region
        .iso_regions()
        .iter()
        .flat_map(|iso| iso.zip_codes().iter().copied())
        .collect();
    zips.sort_unstable();
    zips
}

/// Reverse lookup: finds all postcodes whose Dutch (`nl`) or French (`fr`) municipality list
/// contains `name` (case-insensitive exact name match, trimmed).
///
/// Results are returned in ascending `zip_code` order. Returns an empty `Vec` for empty or
/// whitespace-only input.
///
/// ```
/// use laravel_rust_belgian_postcodes_core::postcodes_by_municipality;
///
/// let brussels = postcodes_by_municipality("brussel");
/// assert_eq!(brussels.len(), 6);
/// assert_eq!(brussels[0].zip_code, 1000);
///
/// let gent = postcodes_by_municipality("Gent");
/// assert!(gent.iter().any(|p| p.zip_code == 9000));
/// ```
#[must_use]
pub fn postcodes_by_municipality(name: &str) -> Vec<&'static Postcode> {
    let query = name.trim().to_lowercase();
    let Ok(index) = MUNICIPALITY_INDEX.binary_search_by_key(&query.as_str(), |&(key, _)| key) else {
        return Vec::new();
    };
    MUNICIPALITY_INDEX[index]
        .1
        .iter()
        .map(|&postcode_index| &POSTCODES[postcode_index])
        .collect()
}

/// Returns all 1,149 Belgian postcodes in ascending `zip_code` order.
#[must_use]
pub const fn all_postcodes() -> &'static [Postcode] {
    &POSTCODES
}

#[cfg(test)]
mod tests {
    use super::MUNICIPALITY_INDEX;

    #[test]
    fn statbel_index_has_657_ordered_keys() {
        assert_eq!(MUNICIPALITY_INDEX.len(), 657);
        assert!(MUNICIPALITY_INDEX.windows(2).all(|pair| pair[0].0 < pair[1].0));
    }
}
