# laravel-rust-belgian-postcodes-core

Rust port of [`optiosteam/belgian-region-zip`](https://github.com/optiosteam/belgian-region-zip) 1.0.0:
Belgian postcodes, municipalities, provinces and regions, with zero runtime dependencies and no
framework requirement.

Use this crate directly in programs without Laravel for Rust, or use
[`laravel-rust-belgian-postcodes`](https://crates.io/crates/laravel-rust-belgian-postcodes) for the
Laravel for Rust service provider and container helpers.

Data matches `optiosteam/belgian-region-zip` 1.0.0 verbatim (11 ISO 3166-2:BE subdivisions, 1,146
postcodes, Dutch and French municipality names) and is generated from the pinned PHP package via
`scripts/embed-data`.

Community package, not affiliated with Laravel. MIT licensed; see [LICENSE](LICENSE) and
[NOTICE](NOTICE).
