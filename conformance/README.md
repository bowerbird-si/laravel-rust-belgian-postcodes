# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case through
`optiosteam/belgian-region-zip` 1.0.0 and writes the results to `fixtures/`. The tests compare the
package's output with those fixtures and name the case's `id` when one differs.

```text
conformance/
├── php/            the Composer project pinning optiosteam/belgian-region-zip 1.0.0
│   │               by composer.lock
│   └── generate.php  writes every fixture; the cases are the calls it makes
├── fixtures/       PHP's output, generated and committed, never edited by hand
└── generate.sh     the regeneration command named in parity.toml
```

## The fixtures

Every case is an object with an `"id"`. A `.jsonl` file holds one case per line for the sweep over
all 1,146 Belgian postcodes; `.json` files hold pretty-printed documents whose `cases` array holds
the rows of one section. Calls that may throw record an `outcome` object: `{"ok": true, "value": ...}`
or `{"ok": false, "exception": "...", "message": "..."}`.

| File | What PHP did |
| --- | --- |
| `inventory.json` | Every public method and property the package declares. No cases. |
| `manifest.json` | Provenance: PHP version, package version, upstream commit, case count. No cases. |
| `regions.json` | `BelgianRegionZipHelper::getRegions()` in file order. |
| `zipcodes.json` | `BelgianRegionZipHelper::getZipCodesByRegionIsoCode()` for all 11 codes, case folding and invalid codes. |
| `municipalities.jsonl` | `BelgianRegionZipHelper::getMunicipalitiesByZipCode()` for every one of the 1,146 postcodes (`null`, `'nl'`, `'fr'`). |
| `municipalities_edges.json` | Language selection and fallback, region filter, region mismatch exception, invalid region fallback, and missing postcodes. |

**A case is one object with an `"id"`, in any fixture file except `inventory.json` and
`manifest.json`.** `parity.toml` gives that number as `[fixtures] count`, and `manifest.json`
repeats it as `cases`.

## Regenerate

Regenerate in the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if the committed fixtures differ from what PHP generates
```

Without Docker, `scripts/kit parity regenerate --local` runs the local PHP; CI's `kit parity check`
compares against the pinned image.

Never edit a fixture by hand.

## Rebuild the embedded data

The core crate embeds generated static tables built from the pinned Composer install:

```sh
conformance/generate.sh
scripts/embed-data
```

## Share the fixtures

The Go port of the same package follows this set. It sets `[fixtures] source` in its `parity.toml`
to this repository at a commit, runs `scripts/kit parity sync`, keeps the ability ids of this
repository's `parity.toml`, and never edits its copy.
