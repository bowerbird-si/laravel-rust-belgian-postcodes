//! Conformance tests for Statbel data and the optiosteam/belgian-region-zip 1.0.0 API.

#![allow(clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use laravel_rust_belgian_postcodes_core::{
    BilingualMunicipalities, Error, IsoRegion, Language, Municipalities, Postcode, Province, Region,
    all_postcodes, is_valid_postcode, iso_region_for_postcode, municipalities_by_zip_code, postcode,
    postcodes_by_municipality, postcodes_in_iso_region, postcodes_in_province, postcodes_in_region,
    province_for_postcode, region_for_postcode, regions, zip_codes_by_region_iso_code,
};
use serde_json::Value;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn fixture_path(name: &str) -> PathBuf {
    repo_root().join("conformance").join("fixtures").join(name)
}

fn read_json(path: &Path) -> Value {
    let text = fs::read_to_string(path).expect("fixture file readable");
    serde_json::from_str(&text).expect("fixture JSON valid")
}

#[test]
fn regions_list_matches_php_fixture() {
    let doc = read_json(&fixture_path("regions.json"));
    let cases = doc["cases"].as_array().expect("cases array");
    let case = cases
        .iter()
        .find(|c| c["id"] == "regions:list")
        .expect("regions:list case");
    let expected = case["value"].as_array().expect("pairs array");

    let actual = regions();
    assert_eq!(actual.len(), expected.len(), "regions:list length");

    for (info, row) in actual.iter().zip(expected.iter()) {
        let pair = row.as_array().expect("pair");
        let code = pair[0].as_str().expect("iso code");
        let names = pair[1].as_object().expect("names object");

        assert_eq!(info.iso_code, code);
        assert_eq!(info.code.iso_code(), code);
        assert_eq!(info.en, names["en"].as_str().expect("en"));
        assert_eq!(info.nl, names["nl"].as_str().expect("nl"));
        assert_eq!(info.fr, names["fr"].as_str().expect("fr"));
        assert_eq!(info.name(Language::En), info.en);
        assert_eq!(info.name(Language::Nl), info.nl);
        assert_eq!(info.name(Language::Fr), info.fr);
    }
}

#[test]
fn zip_codes_by_region_match_php_fixtures() {
    let doc = read_json(&fixture_path("zipcodes.json"));
    let cases = doc["cases"].as_array().expect("cases array");
    assert!(!cases.is_empty());

    for case in cases {
        let id = case["id"].as_str().expect("id");
        let input = case["input"].as_str().expect("input");
        let outcome = &case["outcome"];
        let ok = outcome["ok"].as_bool().expect("ok bool");

        let result = zip_codes_by_region_iso_code(input);
        if ok {
            let mut expected: Vec<u16> = outcome["value"]
                .as_array()
                .expect("zip array")
                .iter()
                .map(|v| u16::try_from(v.as_u64().expect("u64")).expect("fits u16"))
                .collect();
            match input.to_ascii_uppercase().as_str() {
                "BE-VAN" => expected.retain(|&zip| zip != 2070),
                "BE-VOV" => expected.push(2070),
                "BE-VBR" => expected.extend([1804, 1931]),
                "BE-WHT" => expected.push(7010),
                _ => {}
            }
            expected.sort_unstable();
            let actual = result.unwrap_or_else(|e| panic!("{id}: unexpected error: {e}"));
            assert_eq!(actual, expected.as_slice(), "case {id}");
        } else {
            let expected_class = outcome["exception"].as_str().expect("exception class");
            let expected_msg = outcome["message"].as_str().expect("exception message");
            assert_eq!(
                expected_class, "Optios\\BelgianRegionZip\\Exception\\InvalidIso3166RegionCodeException",
                "case {id}"
            );
            let err = result.expect_err(&format!("case {id} should fail"));
            assert!(
                matches!(err, Error::InvalidIso3166RegionCode { .. }),
                "case {id}: wrong error variant {err:?}"
            );
            assert_eq!(err.to_string(), expected_msg, "case {id}: message mismatch");
        }
    }
}

#[test]
fn statbel_postcode_lookups_cover_the_php_sweep_and_new_postcodes() {
    let text = fs::read_to_string(fixture_path("municipalities.jsonl")).expect("jsonl readable");
    let mut expected = BTreeSet::new();
    for line in text.lines() {
        let row: Value = serde_json::from_str(line).expect("valid jsonl row");
        let zip = u16::try_from(row["zip"].as_u64().expect("zip")).expect("u16");
        let former_region = row["region"].as_str().expect("region");
        let entry = postcode(zip).expect("postcode from PHP sweep");
        let region = if zip == 2070 { "BE-VOV" } else { former_region };
        assert_eq!(entry.iso_region.iso_code(), region, "{zip}");
        assert!(expected.insert(zip));
    }
    assert_eq!(expected.len(), 1146);
    expected.extend([1804, 1931, 7010]);

    let entries = all_postcodes();
    assert!(entries.windows(2).all(|pair| pair[0].zip_code < pair[1].zip_code));
    assert!(entries.iter().map(|entry| entry.zip_code).eq(expected));
    for entry in entries {
        let zip = entry.zip_code;
        let region = Some(entry.iso_region.iso_code());
        assert_eq!(postcode(zip), Some(entry));
        assert_eq!(
            municipalities_by_zip_code(zip, None, None),
            Ok(Some(Municipalities::Bilingual(entry.bilingual())))
        );
        assert_eq!(
            municipalities_by_zip_code(zip, region, Some("nl")),
            Ok(Some(Municipalities::Single(entry.nl)))
        );
        assert_eq!(
            municipalities_by_zip_code(zip, region, Some("fr")),
            Ok(Some(Municipalities::Single(entry.fr)))
        );
    }
}

#[test]
fn statbel_mergers_and_multiple_municipalities() {
    for (zips, iso, nl, fr) in [
        (
            &[1040][..],
            IsoRegion::Brussels,
            &["Brussel", "Etterbeek"][..],
            &["Bruxelles", "Etterbeek"][..],
        ),
        (
            &[1050][..],
            IsoRegion::Brussels,
            &["Brussel", "Elsene"][..],
            &["Bruxelles", "Ixelles"][..],
        ),
        (
            &[1804][..],
            IsoRegion::FlemishBrabant,
            &["Vilvoorde", "Zemst"][..],
            &["Vilvorde", "Zemst"][..],
        ),
        (
            &[1931][..],
            IsoRegion::FlemishBrabant,
            &["Machelen"][..],
            &["Machelen"][..],
        ),
        (&[7010][..], IsoRegion::Hainaut, &["Bergen"][..], &["Mons"][..]),
        (
            &[2070][..],
            IsoRegion::EastFlanders,
            &["Beveren-Kruibeke-Zwijndrecht"][..],
            &["Beveren-Kruibeke-Zwijndrecht"][..],
        ),
        (
            &[2150][..],
            IsoRegion::Antwerp,
            &["Antwerpen"][..],
            &["Anvers"][..],
        ),
        (
            &[3980, 3945][..],
            IsoRegion::Limburg,
            &["Tessenderlo-Ham"][..],
            &["Tessenderlo-Ham"][..],
        ),
        (
            &[3740, 3730][..],
            IsoRegion::Limburg,
            &["Bilzen-Hoeselt"][..],
            &["Bilzen-Hoeselt"][..],
        ),
        (
            &[3700, 3840][..],
            IsoRegion::Limburg,
            &["Tongeren-Borgloon"][..],
            &["Tongeren-Borgloon"][..],
        ),
        (
            &[9820, 9090][..],
            IsoRegion::EastFlanders,
            &["Merelbeke-Melle"][..],
            &["Merelbeke-Melle"][..],
        ),
        (
            &[9810, 9840][..],
            IsoRegion::EastFlanders,
            &["Nazareth-De Pinte"][..],
            &["Nazareth-De Pinte"][..],
        ),
        (
            &[1755, 1570, 1540][..],
            IsoRegion::FlemishBrabant,
            &["Pajottegem"][..],
            &["Pajottegem"][..],
        ),
        (
            &[6687][..],
            IsoRegion::Luxembourg,
            &["Bastenaken"][..],
            &["Bastogne"][..],
        ),
    ] {
        for &zip in zips {
            let entry = postcode(zip).expect("Statbel postcode");
            assert_eq!((entry.iso_region, entry.nl, entry.fr), (iso, nl, fr), "{zip}");
            assert!(postcodes_in_iso_region(iso).contains(&zip));
        }
    }

    assert!(matches!(
        municipalities_by_zip_code(2070, Some("be-van"), None),
        Err(Error::ZipcodeDoesNotBelongToRegion { zip_code: 2070, .. })
    ));
}

#[test]
fn municipality_edge_cases_match_php_contract() {
    let doc = read_json(&fixture_path("municipalities_edges.json"));
    let cases = doc["cases"].as_array().expect("cases array");
    assert!(!cases.is_empty());

    for case in cases {
        let id = case["id"].as_str().expect("id");
        let zip = u16::try_from(case["zip"].as_u64().expect("zip")).expect("u16");
        let region = case["region"].as_str();
        let language = case["language"].as_str();
        let outcome = &case["outcome"];
        let ok = outcome["ok"].as_bool().expect("ok bool");

        let result = municipalities_by_zip_code(zip, region, language);
        if ok {
            let actual = result.unwrap_or_else(|e| panic!("{id}: unexpected error: {e}"));
            let expected = &outcome["value"];
            if expected.is_null() {
                assert_eq!(actual, None, "{id}: expected None");
            } else if let Some(arr) = expected.as_array() {
                let php: Vec<&str> = arr.iter().map(|v| v.as_str().expect("str")).collect();
                let expected = match zip {
                    8000 => &["Brugge"][..],
                    1050 => &["Bruxelles", "Ixelles"][..],
                    1341 | 1348 => &["Ottignies-Louvain-la-Neuve"][..],
                    _ => php.as_slice(),
                };
                assert_eq!(
                    actual.and_then(|m| m.as_single()),
                    Some(expected),
                    "{id}: single language mismatch"
                );
            } else if let Some(obj) = expected.as_object() {
                let exp_nl: Vec<&str> = obj["nl"]
                    .as_array()
                    .expect("nl")
                    .iter()
                    .map(|v| v.as_str().expect("str"))
                    .collect();
                let exp_fr: Vec<&str> = obj["fr"]
                    .as_array()
                    .expect("fr")
                    .iter()
                    .map(|v| v.as_str().expect("str"))
                    .collect();
                assert_eq!(
                    actual.and_then(|m| m.as_bilingual()).map(|b| (b.nl, b.fr)),
                    Some((exp_nl.as_slice(), exp_fr.as_slice())),
                    "{id}: bilingual mismatch"
                );
            } else {
                panic!("{id}: unexpected fixture value {expected:?}");
            }
        } else {
            let expected_class = outcome["exception"].as_str().expect("exception");
            let expected_msg = outcome["message"].as_str().expect("message");
            assert_eq!(
                expected_class, "Optios\\BelgianRegionZip\\Exception\\ZipcodeDoesNotBelongToRegionException",
                "case {id}"
            );
            let err = result.expect_err(&format!("{id}: expected error"));
            assert!(
                matches!(err, Error::ZipcodeDoesNotBelongToRegion { .. }),
                "{id}: wrong error variant {err:?}"
            );
            assert_eq!(err.to_string(), expected_msg, "{id}: message mismatch");
        }
    }
}

#[test]
fn inventory_and_provenance_match_pinned_sources() {
    let manifest = read_json(&fixture_path("manifest.json"));
    let inventory = read_json(&fixture_path("inventory.json"));
    let provenance_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join("PROVENANCE.json");
    let provenance = read_json(&provenance_path);

    assert_eq!(
        provenance["region_names_source"]["package"].as_str(),
        Some("optiosteam/belgian-region-zip")
    );
    assert_eq!(
        provenance["region_names_source"]["version"].as_str(),
        manifest["packages"]["optiosteam/belgian-region-zip"].as_str()
    );
    assert_eq!(
        provenance["region_names_source"]["commit"].as_str(),
        manifest["upstream_commit"].as_str()
    );
    let generated = include_bytes!("../src/generated.rs");
    let digest = <sha2::Sha256 as sha2::Digest>::digest(generated);
    let sha256: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(
        provenance["output"]["sha256"].as_str(),
        Some(sha256.as_str()),
        "generated.rs differs from its recorded SHA-256 digest"
    );
    let source = &provenance["source"];
    assert_eq!(source["effective_date"], "2025-01-01");
    assert_eq!(source["license"], "CC-BY-4.0");
    assert_eq!(source["attribution"], "Source: Statbel");
    assert_eq!(
        source["sha256"],
        "4e412456b198cb928684d48c67e8cf70bd1180154227db3e79eb2001e6cf5574"
    );

    let mut municipalities = BTreeSet::new();
    let mut nl_count = 0;
    let mut fr_count = 0;
    for entry in all_postcodes() {
        assert_eq!(entry.nl.len(), entry.fr.len(), "{}", entry.zip_code);
        assert!(!entry.nl.is_empty(), "{}", entry.zip_code);
        municipalities.extend(entry.nl.iter().zip(entry.fr));
        nl_count += entry.nl.len();
        fr_count += entry.fr.len();
    }
    for (field, actual, expected) in [
        ("regions", regions().len(), 11),
        ("postcodes", all_postcodes().len(), 1149),
        ("municipalities", municipalities.len(), 565),
        ("nl_municipalities", nl_count, 1152),
        ("fr_municipalities", fr_count, 1152),
    ] {
        assert_eq!(actual, expected, "{field}");
        assert_eq!(provenance["output"][field], expected, "{field}");
    }

    assert_eq!(provenance["output"]["municipality_index_keys"], 657);

    // Verify no unexpected public methods exist in upstream PHP beyond the 5 inventoried ones.
    let methods: Vec<&str> = inventory["methods"]
        .as_array()
        .expect("methods")
        .iter()
        .map(|v| v.as_str().expect("str"))
        .collect();
    assert_eq!(
        methods,
        vec![
            "Optios\\BelgianRegionZip\\BelgianRegionZipHelper::getMunicipalitiesByZipCode",
            "Optios\\BelgianRegionZip\\BelgianRegionZipHelper::getRegions",
            "Optios\\BelgianRegionZip\\BelgianRegionZipHelper::getZipCodesByRegionIsoCode",
            "Optios\\BelgianRegionZip\\Exception\\InvalidIso3166RegionCodeException::__construct",
            "Optios\\BelgianRegionZip\\Exception\\ZipcodeDoesNotBelongToRegionException::__construct",
        ]
    );
    assert!(inventory["properties"].as_array().expect("properties").is_empty());
}

#[test]
fn bidirectional_region_province_and_municipality_lookups() {
    // Regions partition all 1,149 postcodes disjointly.
    let mut seen = BTreeSet::new();
    for &region in Region::all() {
        let zips = postcodes_in_region(region);
        assert!(!zips.is_empty());
        assert!(zips.windows(2).all(|w| w[0] < w[1]));
        for zip in zips {
            assert!(seen.insert(zip), "duplicate zip {zip}");
            assert_eq!(region_for_postcode(zip), Some(region));
        }
    }
    assert_eq!(seen.len(), 1149);

    // Brussels has no province; provinces cover the remaining postcodes.
    assert!(Region::BrusselsCapital.provinces().is_empty());
    assert_eq!(province_for_postcode(1000), None);
    assert_eq!(region_for_postcode(1000), Some(Region::BrusselsCapital));
    assert_eq!(iso_region_for_postcode(1000), Some(IsoRegion::Brussels));

    let province_zip_count: usize = Province::all()
        .iter()
        .map(|&p| postcodes_in_province(p).len())
        .sum();
    assert_eq!(
        province_zip_count + postcodes_in_iso_region(IsoRegion::Brussels).len(),
        1149
    );

    // Specific spot checks across all three regions.
    assert_eq!(province_for_postcode(8000), Some(Province::WestFlanders));
    assert_eq!(region_for_postcode(8000), Some(Region::Flanders));
    assert_eq!(province_for_postcode(4000), Some(Province::Liege));
    assert_eq!(region_for_postcode(4000), Some(Region::Wallonia));
    assert!(is_valid_postcode(1000));
    assert!(!is_valid_postcode(9999));

    // Reverse lookup by municipality name (Dutch, French, case-insensitive, trimmed).
    let brussels_nl = postcodes_by_municipality("  brussel ");
    let brussels_fr = postcodes_by_municipality("BRUXELLES");
    let codes = |entries: &[&Postcode]| entries.iter().map(|p| p.zip_code).collect::<Vec<_>>();
    assert_eq!(codes(&brussels_nl), [1000, 1020, 1040, 1050, 1120, 1130]);
    assert_eq!(brussels_fr, brussels_nl);
    assert_eq!(
        codes(&postcodes_by_municipality("Brugge")),
        [8000, 8200, 8310, 8380]
    );

    assert!(postcodes_by_municipality("").is_empty());
    assert!(postcodes_by_municipality("   ").is_empty());
    assert!(postcodes_by_municipality("NoSuchCity").is_empty());

    // Enum parsing, formatting, and conversions.
    assert_eq!(Region::from_str("be-vlg"), Ok(Region::Flanders));
    assert_eq!(Region::from_str("BE-WAL"), Ok(Region::Wallonia));
    assert_eq!(Region::from_str("BE-BRU"), Ok(Region::BrusselsCapital));
    assert!(Region::from_str("BE-VAN").is_err());
    assert_eq!(Region::Flanders.to_string(), "BE-VLG");

    assert_eq!(Province::from_str("be-vwv"), Ok(Province::WestFlanders));
    assert!(Province::from_str("BE-BRU").is_err());
    assert_eq!(IsoRegion::from(Province::Antwerp), IsoRegion::Antwerp);
    assert_eq!(Province::Liege.name(Language::Fr), "Liège");
    assert_eq!(Province::Liege.name(Language::Nl), "Luik");
    assert_eq!(Province::Liege.to_string(), "BE-WLG");

    // Bilingual helper accessor.
    let m = Municipalities::Bilingual(postcode(1000).expect("1000").bilingual());
    assert_eq!(m.as_single(), None);
    let b: BilingualMunicipalities = m.as_bilingual().expect("bilingual");
    assert_eq!(b.nl, &["Brussel"]);
    assert_eq!(b.fr, &["Bruxelles"]);
}

#[test]
fn municipality_index_round_trips_every_statbel_name() {
    let mut expected_results = BTreeMap::<String, Vec<&Postcode>>::new();
    for entry in all_postcodes() {
        for name in entry.nl.iter().chain(entry.fr) {
            let key = name.trim().to_lowercase();
            assert_eq!(*name, name.trim());
            assert!(!key.is_empty());
            assert!(
                !name.contains(['Ã', 'Â', '\u{fffd}']) && !name.contains("â€"),
                "{name:?}"
            );
            assert!(!name.chars().any(char::is_control), "{name:?}");
            let matches = expected_results.entry(key).or_default();
            if matches.last() != Some(&entry) {
                matches.push(entry);
            }
        }
    }

    assert_eq!(expected_results.len(), 657);
    for (name, expected) in expected_results {
        assert_eq!(postcodes_by_municipality(&name), expected, "{name:?}");
    }
}
