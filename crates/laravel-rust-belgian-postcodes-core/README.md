# laravel-rust-belgian-postcodes-core

Rust port of [`optiosteam/belgian-region-zip`](https://github.com/optiosteam/belgian-region-zip) 1.0.0:
Belgian postcodes, municipalities, provinces and regions, with zero runtime dependencies and no
framework requirement.

Use this crate directly in programs without Laravel for Rust, or use
[`laravel-rust-belgian-postcodes`](https://crates.io/crates/laravel-rust-belgian-postcodes) for the
Laravel for Rust service provider and container helpers.

The tables cover 11 ISO 3166-2:BE subdivisions, 1,149 postcodes and 565 administrative municipalities
in Dutch and French. Source: Statbel's CC BY 4.0 conversion table valid from 1 January 2025.
Subdivision names follow `optiosteam/belgian-region-zip` 1.0.0.

Community package, not affiliated with Laravel. Distributed under `MIT AND CC-BY-4.0`.
See [LICENSE](LICENSE), [NOTICE](NOTICE) and the [CC BY 4.0 licence text](LICENSES/CC-BY-4.0.txt).
