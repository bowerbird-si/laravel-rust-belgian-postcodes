//! Rust port of optiosteam/belgian-region-zip: TODO: one sentence on what laravel-rust-belgian-postcodes does.
//!
//! Upstream: <https://github.com/optiosteam/belgian-region-zip>
//!
//! ```
//! assert_eq!(laravel_rust_belgian_postcodes::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_belgian_postcodes::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
