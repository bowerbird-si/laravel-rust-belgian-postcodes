//! Domain types for Belgian regions, provinces, ISO 3166-2 subdivisions and postcodes.

use std::fmt;
use std::str::FromStr;

use crate::error::Error;
use crate::generated::{REGION_ZIP_CODES, REGIONS};

/// Display language for region and province names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Language {
    /// English (`"en"`).
    En,
    /// Dutch (`"nl"`).
    Nl,
    /// French (`"fr"`).
    Fr,
}

impl Language {
    /// Two-letter lowercase language code (`"en"`, `"nl"`, or `"fr"`).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Nl => "nl",
            Self::Fr => "fr",
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// One of Belgium's three constitutional regions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Region {
    /// Brussels-Capital Region (`BE-BRU`). Has no provinces.
    BrusselsCapital,
    /// Flemish Region / Flanders (`BE-VLG`). Contains five provinces.
    Flanders,
    /// Walloon Region / Wallonia (`BE-WAL`). Contains five provinces.
    Wallonia,
}

const ALL_REGIONS: [Region; 3] = [Region::BrusselsCapital, Region::Flanders, Region::Wallonia];

const FLANDERS_PROVINCES: [Province; 5] = [
    Province::FlemishBrabant,
    Province::Antwerp,
    Province::Limburg,
    Province::WestFlanders,
    Province::EastFlanders,
];

const WALLONIA_PROVINCES: [Province; 5] = [
    Province::WalloonBrabant,
    Province::Liege,
    Province::Namur,
    Province::Hainaut,
    Province::Luxembourg,
];

const BRUSSELS_ISO_REGIONS: [IsoRegion; 1] = [IsoRegion::Brussels];

const FLANDERS_ISO_REGIONS: [IsoRegion; 5] = [
    IsoRegion::FlemishBrabant,
    IsoRegion::Antwerp,
    IsoRegion::Limburg,
    IsoRegion::WestFlanders,
    IsoRegion::EastFlanders,
];

const WALLONIA_ISO_REGIONS: [IsoRegion; 5] = [
    IsoRegion::WalloonBrabant,
    IsoRegion::Liege,
    IsoRegion::Namur,
    IsoRegion::Hainaut,
    IsoRegion::Luxembourg,
];

impl Region {
    /// All three Belgian regions (`BrusselsCapital`, `Flanders`, `Wallonia`).
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &ALL_REGIONS
    }

    /// ISO 3166-2:BE region code (`"BE-BRU"`, `"BE-VLG"`, or `"BE-WAL"`).
    #[must_use]
    pub const fn iso_code(self) -> &'static str {
        match self {
            Self::BrusselsCapital => "BE-BRU",
            Self::Flanders => "BE-VLG",
            Self::Wallonia => "BE-WAL",
        }
    }

    /// Name of the region in the requested language.
    #[must_use]
    pub const fn name(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::BrusselsCapital, Language::En) => "Brussels-Capital",
            (Self::BrusselsCapital, Language::Nl) => "Brussel",
            (Self::BrusselsCapital, Language::Fr) => "Bruxelles",
            (Self::Flanders, Language::En) => "Flanders",
            (Self::Flanders, Language::Nl) => "Vlaanderen",
            (Self::Flanders, Language::Fr) => "Flandre",
            (Self::Wallonia, Language::En) => "Wallonia",
            (Self::Wallonia, Language::Nl) => "Wallonië",
            (Self::Wallonia, Language::Fr) => "Wallonie",
        }
    }

    /// Provinces inside this region. Empty for [`Region::BrusselsCapital`].
    #[must_use]
    pub const fn provinces(self) -> &'static [Province] {
        match self {
            Self::BrusselsCapital => &[],
            Self::Flanders => &FLANDERS_PROVINCES,
            Self::Wallonia => &WALLONIA_PROVINCES,
        }
    }

    /// The ISO 3166-2 postal subdivisions belonging to this region.
    #[must_use]
    pub const fn iso_regions(self) -> &'static [IsoRegion] {
        match self {
            Self::BrusselsCapital => &BRUSSELS_ISO_REGIONS,
            Self::Flanders => &FLANDERS_ISO_REGIONS,
            Self::Wallonia => &WALLONIA_ISO_REGIONS,
        }
    }
}

impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.iso_code())
    }
}

impl FromStr for Region {
    type Err = Error;

    /// Parses an ISO 3166-2:BE region code (`"BE-BRU"`, `"BE-VLG"`, or `"BE-WAL"`),
    /// ASCII case-insensitively.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let upper = s.to_ascii_uppercase();
        match upper.as_str() {
            "BE-BRU" => Ok(Self::BrusselsCapital),
            "BE-VLG" => Ok(Self::Flanders),
            "BE-WAL" => Ok(Self::Wallonia),
            _ => Err(Error::InvalidIso3166RegionCode { code: upper }),
        }
    }
}

/// One of Belgium's ten provinces.
///
/// Brussels-Capital (`BE-BRU`) is a constitutional region rather than a province; see [`Region`]
/// and [`IsoRegion`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Province {
    /// Walloon Brabant (`BE-WBR`, Wallonia).
    WalloonBrabant,
    /// Flemish Brabant (`BE-VBR`, Flanders).
    FlemishBrabant,
    /// Antwerp (`BE-VAN`, Flanders).
    Antwerp,
    /// Limburg (`BE-VLI`, Flanders).
    Limburg,
    /// Liège (`BE-WLG`, Wallonia).
    Liege,
    /// Namur (`BE-WNA`, Wallonia).
    Namur,
    /// Hainaut (`BE-WHT`, Wallonia).
    Hainaut,
    /// Luxembourg (`BE-WLX`, Wallonia).
    Luxembourg,
    /// West Flanders (`BE-VWV`, Flanders).
    WestFlanders,
    /// East Flanders (`BE-VOV`, Flanders).
    EastFlanders,
}

const ALL_PROVINCES: [Province; 10] = [
    Province::WalloonBrabant,
    Province::FlemishBrabant,
    Province::Antwerp,
    Province::Limburg,
    Province::Liege,
    Province::Namur,
    Province::Hainaut,
    Province::Luxembourg,
    Province::WestFlanders,
    Province::EastFlanders,
];

impl Province {
    /// All ten Belgian provinces, in the order of PHP's `belgian_region_iso3166.json`.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &ALL_PROVINCES
    }

    /// ISO 3166-2:BE province code (for example `"BE-VWV"`).
    #[must_use]
    pub const fn iso_code(self) -> &'static str {
        self.iso_region().iso_code()
    }

    /// The constitutional region containing this province ([`Region::Flanders`] or
    /// [`Region::Wallonia`]).
    #[must_use]
    pub const fn region(self) -> Region {
        self.iso_region().region()
    }

    /// The corresponding [`IsoRegion`] subdivision variant.
    #[must_use]
    pub const fn iso_region(self) -> IsoRegion {
        match self {
            Self::WalloonBrabant => IsoRegion::WalloonBrabant,
            Self::FlemishBrabant => IsoRegion::FlemishBrabant,
            Self::Antwerp => IsoRegion::Antwerp,
            Self::Limburg => IsoRegion::Limburg,
            Self::Liege => IsoRegion::Liege,
            Self::Namur => IsoRegion::Namur,
            Self::Hainaut => IsoRegion::Hainaut,
            Self::Luxembourg => IsoRegion::Luxembourg,
            Self::WestFlanders => IsoRegion::WestFlanders,
            Self::EastFlanders => IsoRegion::EastFlanders,
        }
    }

    /// Name of the province in the requested language, matching PHP's `belgian_region_iso3166.json`.
    #[must_use]
    pub const fn name(self, language: Language) -> &'static str {
        self.iso_region().name(language)
    }

    /// All postcodes belonging to this province, in ascending numerical order.
    #[must_use]
    pub const fn zip_codes(self) -> &'static [u16] {
        self.iso_region().zip_codes()
    }
}

impl fmt::Display for Province {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.iso_code())
    }
}

impl FromStr for Province {
    type Err = Error;

    /// Parses one of the ten Belgian province ISO 3166-2 codes, ASCII case-insensitively.
    /// Rejects `"BE-BRU"` because Brussels-Capital is a region, not a province.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let upper = s.to_ascii_uppercase();
        match upper.as_str() {
            "BE-WBR" => Ok(Self::WalloonBrabant),
            "BE-VBR" => Ok(Self::FlemishBrabant),
            "BE-VAN" => Ok(Self::Antwerp),
            "BE-VLI" => Ok(Self::Limburg),
            "BE-WLG" => Ok(Self::Liege),
            "BE-WNA" => Ok(Self::Namur),
            "BE-WHT" => Ok(Self::Hainaut),
            "BE-WLX" => Ok(Self::Luxembourg),
            "BE-VWV" => Ok(Self::WestFlanders),
            "BE-VOV" => Ok(Self::EastFlanders),
            _ => Err(Error::InvalidIso3166RegionCode { code: upper }),
        }
    }
}

/// One of the 11 ISO 3166-2:BE postal subdivisions returned by PHP's
/// `BelgianRegionZipHelper::getRegions()`: Brussels-Capital (`BE-BRU`) and the ten provinces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum IsoRegion {
    /// Brussels-Capital (`BE-BRU`).
    Brussels,
    /// Walloon Brabant (`BE-WBR`).
    WalloonBrabant,
    /// Flemish Brabant (`BE-VBR`).
    FlemishBrabant,
    /// Antwerp (`BE-VAN`).
    Antwerp,
    /// Limburg (`BE-VLI`).
    Limburg,
    /// Liège (`BE-WLG`).
    Liege,
    /// Namur (`BE-WNA`).
    Namur,
    /// Hainaut (`BE-WHT`).
    Hainaut,
    /// Luxembourg (`BE-WLX`).
    Luxembourg,
    /// West Flanders (`BE-VWV`).
    WestFlanders,
    /// East Flanders (`BE-VOV`).
    EastFlanders,
}

const ALL_ISO_REGIONS: [IsoRegion; 11] = [
    IsoRegion::Brussels,
    IsoRegion::WalloonBrabant,
    IsoRegion::FlemishBrabant,
    IsoRegion::Antwerp,
    IsoRegion::Limburg,
    IsoRegion::Liege,
    IsoRegion::Namur,
    IsoRegion::Hainaut,
    IsoRegion::Luxembourg,
    IsoRegion::WestFlanders,
    IsoRegion::EastFlanders,
];

impl IsoRegion {
    /// Parses one of the 11 Belgian ISO 3166-2 postal subdivision codes ASCII case-insensitively
    /// without allocating.
    pub(crate) fn parse_borrowed(s: &str) -> Option<Self> {
        if s.len() != 6 {
            return None;
        }
        if s.eq_ignore_ascii_case("BE-BRU") {
            Some(Self::Brussels)
        } else if s.eq_ignore_ascii_case("BE-WBR") {
            Some(Self::WalloonBrabant)
        } else if s.eq_ignore_ascii_case("BE-VBR") {
            Some(Self::FlemishBrabant)
        } else if s.eq_ignore_ascii_case("BE-VAN") {
            Some(Self::Antwerp)
        } else if s.eq_ignore_ascii_case("BE-VLI") {
            Some(Self::Limburg)
        } else if s.eq_ignore_ascii_case("BE-WLG") {
            Some(Self::Liege)
        } else if s.eq_ignore_ascii_case("BE-WNA") {
            Some(Self::Namur)
        } else if s.eq_ignore_ascii_case("BE-WHT") {
            Some(Self::Hainaut)
        } else if s.eq_ignore_ascii_case("BE-WLX") {
            Some(Self::Luxembourg)
        } else if s.eq_ignore_ascii_case("BE-VWV") {
            Some(Self::WestFlanders)
        } else if s.eq_ignore_ascii_case("BE-VOV") {
            Some(Self::EastFlanders)
        } else {
            None
        }
    }

    /// All 11 subdivisions in the exact order of PHP's `BelgianRegionZipHelper::getRegions()`.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &ALL_ISO_REGIONS
    }

    /// ISO 3166-2:BE code string (for example `"BE-BRU"` or `"BE-VWV"`).
    #[must_use]
    pub const fn iso_code(self) -> &'static str {
        self.info().iso_code
    }

    /// The constitutional [`Region`] (`BrusselsCapital`, `Flanders`, or `Wallonia`).
    #[must_use]
    pub const fn region(self) -> Region {
        self.info().region
    }

    /// The [`Province`], or `None` for [`IsoRegion::Brussels`].
    #[must_use]
    pub const fn province(self) -> Option<Province> {
        self.info().province
    }

    /// Full [`RegionInfo`] row from PHP's `belgian_region_iso3166.json`.
    #[must_use]
    pub const fn info(self) -> &'static RegionInfo {
        match self {
            Self::Brussels => &REGIONS[0],
            Self::WalloonBrabant => &REGIONS[1],
            Self::FlemishBrabant => &REGIONS[2],
            Self::Antwerp => &REGIONS[3],
            Self::Limburg => &REGIONS[4],
            Self::Liege => &REGIONS[5],
            Self::Namur => &REGIONS[6],
            Self::Hainaut => &REGIONS[7],
            Self::Luxembourg => &REGIONS[8],
            Self::WestFlanders => &REGIONS[9],
            Self::EastFlanders => &REGIONS[10],
        }
    }

    /// Localized name from PHP's `belgian_region_iso3166.json`.
    #[must_use]
    pub const fn name(self, language: Language) -> &'static str {
        self.info().name(language)
    }

    /// All postcodes belonging to this subdivision, in ascending order.
    ///
    /// PHP: `BelgianRegionZipHelper::getZipCodesByRegionIsoCode($regionIsoCode)`.
    #[must_use]
    pub const fn zip_codes(self) -> &'static [u16] {
        match self {
            Self::Brussels => REGION_ZIP_CODES[0],
            Self::WalloonBrabant => REGION_ZIP_CODES[1],
            Self::FlemishBrabant => REGION_ZIP_CODES[2],
            Self::Antwerp => REGION_ZIP_CODES[3],
            Self::Limburg => REGION_ZIP_CODES[4],
            Self::Liege => REGION_ZIP_CODES[5],
            Self::Namur => REGION_ZIP_CODES[6],
            Self::Hainaut => REGION_ZIP_CODES[7],
            Self::Luxembourg => REGION_ZIP_CODES[8],
            Self::WestFlanders => REGION_ZIP_CODES[9],
            Self::EastFlanders => REGION_ZIP_CODES[10],
        }
    }
}

impl From<Province> for IsoRegion {
    fn from(province: Province) -> Self {
        province.iso_region()
    }
}

impl fmt::Display for IsoRegion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.iso_code())
    }
}

impl FromStr for IsoRegion {
    type Err = Error;

    /// Parses one of the 11 Belgian ISO 3166-2 postal subdivision codes, ASCII case-insensitively.
    ///
    /// Matches the validation of PHP's `BelgianRegionZipHelper::getZipCodesByRegionIsoCode()`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_borrowed(s).ok_or_else(|| Error::InvalidIso3166RegionCode {
            code: s.to_ascii_uppercase(),
        })
    }
}

/// One entry of PHP's `BelgianRegionZipHelper::getRegions()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct RegionInfo {
    /// ISO 3166-2:BE code string (for example `"BE-BRU"`).
    pub iso_code: &'static str,
    /// Typed [`IsoRegion`] variant.
    pub code: IsoRegion,
    /// Constitutional [`Region`] (`BrusselsCapital`, `Flanders`, or `Wallonia`).
    pub region: Region,
    /// [`Province`] for the ten provinces, or `None` for Brussels-Capital.
    pub province: Option<Province>,
    /// English name (`"en"` in PHP).
    pub en: &'static str,
    /// Dutch name (`"nl"` in PHP).
    pub nl: &'static str,
    /// French name (`"fr"` in PHP).
    pub fr: &'static str,
}

impl RegionInfo {
    /// Name in the requested [`Language`].
    #[must_use]
    pub const fn name(&self, language: Language) -> &'static str {
        match language {
            Language::En => self.en,
            Language::Nl => self.nl,
            Language::Fr => self.fr,
        }
    }
}

/// Full metadata for one Belgian postcode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Postcode {
    /// Four-digit Belgian postal code (`1000..=9992`).
    pub zip_code: u16,
    /// ISO 3166-2:BE subdivision (`BE-BRU` or one of the ten provinces).
    pub iso_region: IsoRegion,
    /// Constitutional region (`BrusselsCapital`, `Flanders`, or `Wallonia`).
    pub region: Region,
    /// Province, or `None` for Brussels-Capital.
    pub province: Option<Province>,
    /// Dutch (`nl`) administrative municipality names from Statbel.
    pub nl: &'static [&'static str],
    /// French (`fr`) administrative municipality names from Statbel.
    pub fr: &'static [&'static str],
}

impl Postcode {
    /// Both Dutch and French municipality names as [`BilingualMunicipalities`].
    #[must_use]
    pub const fn bilingual(&self) -> BilingualMunicipalities {
        BilingualMunicipalities {
            nl: self.nl,
            fr: self.fr,
        }
    }
}

/// Both Dutch and French municipality lists for one postcode.
///
/// PHP: `['nl' => [...], 'fr' => [...]]` returned by
/// `BelgianRegionZipHelper::getMunicipalitiesByZipCode()` when `$languageCode` is `null` or
/// neither `'nl'` nor `'fr'`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct BilingualMunicipalities {
    /// Dutch (`nl`) municipality names.
    pub nl: &'static [&'static str],
    /// French (`fr`) municipality names.
    pub fr: &'static [&'static str],
}

/// Result of [`crate::municipalities_by_zip_code`], matching PHP's two return shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Municipalities {
    /// Names in one requested language (`"nl"` or `"fr"`).
    Single(&'static [&'static str]),
    /// Both Dutch and French names (when language is `None` or unrecognized).
    Bilingual(BilingualMunicipalities),
}

impl Municipalities {
    /// Returns the slice if this is [`Municipalities::Single`].
    #[must_use]
    pub const fn as_single(&self) -> Option<&'static [&'static str]> {
        match self {
            Self::Single(names) => Some(names),
            Self::Bilingual(_) => None,
        }
    }

    /// Returns the bilingual pair if this is [`Municipalities::Bilingual`].
    #[must_use]
    pub const fn as_bilingual(&self) -> Option<BilingualMunicipalities> {
        match self {
            Self::Single(_) => None,
            Self::Bilingual(both) => Some(*both),
        }
    }
}
