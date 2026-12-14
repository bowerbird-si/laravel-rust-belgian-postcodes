//! Integration tests for the Laravel for Rust 0.3 adapter against the PHP contract and Statbel data.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use laravel::Application;
use laravel::config::Env;
use laravel_rust_belgian_postcodes::{
    BelgianPostcodes, BelgianPostcodesServiceProvider, Error, IsoRegion, Municipalities, Province, Region,
    all_postcodes, belgian_postcodes, is_valid_postcode, iso_region_for_postcode, municipalities_by_zip_code,
    postcode, postcodes_by_municipality, postcodes_in_iso_region, postcodes_in_province, postcodes_in_region,
    province_for_postcode, region_for_postcode, regions, zip_codes_by_region_iso_code,
};
use serde_json::Value;

fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .join("conformance")
        .join("fixtures")
        .join(name)
}

fn read_json(name: &str) -> Value {
    let text = fs::read_to_string(fixture_path(name)).expect("fixture readable");
    serde_json::from_str(&text).expect("fixture JSON valid")
}

fn app() -> Application {
    let root = std::env::temp_dir().join(format!(
        "laravel-rust-belgian-postcodes-adapter/{}",
        std::process::id()
    ));
    fs::create_dir_all(&root).unwrap_or_else(|e| panic!("{}: {e}", root.display()));
    let env = [
        ("APP_BASE_PATH", root.to_string_lossy().to_string()),
        (
            "APP_KEY",
            "base64:AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=".to_owned(),
        ),
        ("APP_ENV", "testing".to_owned()),
    ];
    Application::configure()
        .replace_env(Env::from_iter(env))
        .with_providers(|providers| {
            providers.add(BelgianPostcodesServiceProvider::new());
        })
        .create()
}

#[tokio::test]
async fn provider_registers_belgian_postcodes_service() {
    let application = app();
    application
        .scope(async || {
            let service = laravel::resolve::<BelgianPostcodes>().await?;
            assert_eq!(service.regions().len(), 11);
            assert_eq!(service.all_postcodes().len(), 1149);
            assert_eq!(service.region_for_postcode(1000), Some(Region::BrusselsCapital));
            assert_eq!(service.province_for_postcode(1000), None);
            assert_eq!(service.province_for_postcode(8000), Some(Province::WestFlanders));
            assert_eq!(service.iso_region_for_postcode(4000), Some(IsoRegion::Liege));
            assert!(service.is_valid_postcode(2000));
            assert!(!service.is_valid_postcode(9999));

            let same = belgian_postcodes().await?;
            assert_eq!(*same, *service);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn adapter_helpers_match_php_fixtures() {
    let regions_doc = read_json("regions.json");
    let zipcodes_doc = read_json("zipcodes.json");
    let edges_doc = read_json("municipalities_edges.json");

    let application = app();
    application
        .scope(async || {
            // regions()
            let expected_regions = regions_doc["cases"][0]["value"].as_array().unwrap();
            let got_regions = regions().await?;
            assert_eq!(got_regions.len(), expected_regions.len());
            for (info, row) in got_regions.iter().zip(expected_regions.iter()) {
                assert_eq!(info.iso_code, row[0].as_str().unwrap());
                assert_eq!(info.en, row[1]["en"].as_str().unwrap());
                assert_eq!(info.nl, row[1]["nl"].as_str().unwrap());
                assert_eq!(info.fr, row[1]["fr"].as_str().unwrap());
            }

            // zip_codes_by_region_iso_code()
            for case in zipcodes_doc["cases"].as_array().unwrap() {
                let id = case["id"].as_str().unwrap();
                let input = case["input"].as_str().unwrap();
                let outcome = &case["outcome"];
                let res = zip_codes_by_region_iso_code(input).await?;
                if outcome["ok"].as_bool().unwrap() {
                    let mut expected: Vec<u16> = outcome["value"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| u16::try_from(v.as_u64().unwrap()).unwrap())
                        .collect();
                    match input.to_ascii_uppercase().as_str() {
                        "BE-VAN" => expected.retain(|&zip| zip != 2070),
                        "BE-VOV" => expected.push(2070),
                        "BE-VBR" => expected.extend([1804, 1931]),
                        "BE-WHT" => expected.push(7010),
                        _ => {}
                    }
                    expected.sort_unstable();
                    assert_eq!(res.unwrap(), expected.as_slice(), "{id}");
                } else {
                    let err = res.unwrap_err();
                    assert!(matches!(err, Error::InvalidIso3166RegionCode { .. }), "{id}");
                    assert_eq!(err.to_string(), outcome["message"].as_str().unwrap(), "{id}");
                }
            }

            // municipalities_by_zip_code()
            for case in edges_doc["cases"].as_array().unwrap() {
                let id = case["id"].as_str().unwrap();
                let zip = u16::try_from(case["zip"].as_u64().unwrap()).unwrap();
                let region = case["region"].as_str();
                let language = case["language"].as_str();
                let outcome = &case["outcome"];
                let res = municipalities_by_zip_code(zip, region, language).await?;
                if outcome["ok"].as_bool().unwrap() {
                    let actual = res.unwrap();
                    let expected = &outcome["value"];
                    if expected.is_null() {
                        assert_eq!(actual, None, "{id}");
                    } else if let Some(arr) = expected.as_array() {
                        let exp: Vec<&str> = arr.iter().map(|v| v.as_str().unwrap()).collect();
                        let expected = match zip {
                            8000 => &["Brugge"][..],
                            1050 => &["Bruxelles", "Ixelles"][..],
                            1341 | 1348 => &["Ottignies-Louvain-la-Neuve"][..],
                            _ => exp.as_slice(),
                        };
                        assert_eq!(actual.and_then(|m| m.as_single()), Some(expected), "{id}");
                    } else {
                        let exp_nl: Vec<&str> = expected["nl"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|v| v.as_str().unwrap())
                            .collect();
                        let exp_fr: Vec<&str> = expected["fr"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|v| v.as_str().unwrap())
                            .collect();
                        assert_eq!(
                            actual.and_then(|m| m.as_bilingual()).map(|b| (b.nl, b.fr)),
                            Some((exp_nl.as_slice(), exp_fr.as_slice())),
                            "{id}"
                        );
                    }
                } else {
                    let err = res.unwrap_err();
                    assert!(matches!(err, Error::ZipcodeDoesNotBelongToRegion { .. }), "{id}");
                    assert_eq!(err.to_string(), outcome["message"].as_str().unwrap(), "{id}");
                }
            }

            // Bidirectional container helpers
            assert_eq!(
                postcode(1000).await?.map(|p| p.region),
                Some(Region::BrusselsCapital)
            );
            assert!(is_valid_postcode(8000).await?);
            assert_eq!(region_for_postcode(8000).await?, Some(Region::Flanders));
            assert_eq!(province_for_postcode(8000).await?, Some(Province::WestFlanders));
            assert_eq!(
                iso_region_for_postcode(8000).await?,
                Some(IsoRegion::WestFlanders)
            );
            assert_eq!(postcodes_in_iso_region(IsoRegion::Brussels).await?.len(), 22);
            assert_eq!(postcodes_in_province(Province::WestFlanders).await?.len(), 104);
            assert_eq!(postcodes_in_region(Region::BrusselsCapital).await?.len(), 22);
            assert_eq!(postcodes_by_municipality("Bruxelles").await?.len(), 6);
            assert_eq!(
                iso_region_for_postcode(2070).await?,
                Some(IsoRegion::EastFlanders)
            );
            assert_eq!(
                municipalities_by_zip_code(2070, Some("BE-VOV"), Some("nl"))
                    .await?
                    .unwrap(),
                Some(Municipalities::Single(&["Beveren-Kruibeke-Zwijndrecht"]))
            );
            let entry = postcode(1804).await?.expect("1804");
            assert_eq!(entry.iso_region, IsoRegion::FlemishBrabant);
            assert_eq!(entry.nl, ["Vilvoorde", "Zemst"]);
            assert_eq!(entry.fr, ["Vilvorde", "Zemst"]);
            assert_eq!(all_postcodes().await?.len(), 1149);

            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn helpers_return_error_outside_application_scope() {
    let Err(err) = belgian_postcodes().await else {
        panic!("belgian_postcodes() must fail outside app scope");
    };
    assert!(err.to_string().contains("application context"));

    let Err(err) = postcode(1000).await else {
        panic!("postcode() must fail outside app scope");
    };
    assert!(err.to_string().contains("application context"));
}

#[tokio::test]
async fn helpers_return_error_when_provider_not_registered() {
    let root = std::env::temp_dir().join(format!(
        "laravel-rust-belgian-postcodes-no-provider/{}",
        std::process::id()
    ));
    fs::create_dir_all(&root).unwrap_or_else(|e| panic!("{}: {e}", root.display()));
    let env = [
        ("APP_BASE_PATH", root.to_string_lossy().to_string()),
        (
            "APP_KEY",
            "base64:AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=".to_owned(),
        ),
        ("APP_ENV", "testing".to_owned()),
    ];
    let application = Application::configure().replace_env(Env::from_iter(env)).create();
    application
        .scope(async || {
            assert!(belgian_postcodes().await.is_err());
            assert!(postcode(1000).await.is_err());
        })
        .await;
}
