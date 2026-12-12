//! Error types matching the exceptions of `optiosteam/belgian-region-zip`.

use std::fmt;

/// Errors returned by Belgian postcode and region lookups.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The supplied string is not one of the 11 Belgian ISO 3166-2 postal region codes.
    ///
    /// PHP: `Optios\BelgianRegionZip\Exception\InvalidIso3166RegionCodeException`.
    /// The `code` field holds the ASCII-uppercased input, matching PHP's `strtoupper()`.
    ///
    /// The `Display` message includes this input verbatim after ASCII uppercasing for PHP
    /// exception-message parity. Escape control characters when logging untrusted input as plain text.
    InvalidIso3166RegionCode {
        /// The uppercased input that was not recognized.
        code: String,
    },
    /// The supplied postcode does not belong to the requested Belgian ISO 3166-2 region.
    ///
    /// PHP: `Optios\BelgianRegionZip\Exception\ZipcodeDoesNotBelongToRegionException`.
    /// The `region_iso_code` field holds the ASCII-uppercased region code.
    ZipcodeDoesNotBelongToRegion {
        /// The postcode that was looked up.
        zip_code: u16,
        /// The uppercased valid ISO 3166-2 region code that does not contain `zip_code`.
        region_iso_code: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidIso3166RegionCode { code } => {
                write!(f, "{code} is not a valid 3166 iso code for Belgium")
            }
            Self::ZipcodeDoesNotBelongToRegion {
                zip_code,
                region_iso_code,
            } => {
                write!(
                    f,
                    "Zip code {zip_code} does not belong to region {region_iso_code}"
                )
            }
        }
    }
}

impl std::error::Error for Error {}
